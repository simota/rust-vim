#!/usr/bin/env python3
"""Exercise CI container orchestration without a Docker daemon."""
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time
import unittest


SCRIPT = Path(__file__).with_name('ci-shards.sh').resolve()
DOCKER = r'''
import fcntl,json,os,pathlib,signal,sys,time
root=pathlib.Path(os.environ['MOCK_DOCKER_STATE'])
args=sys.argv[1:]
with (root/'events.jsonl').open('a') as events:
    fcntl.flock(events,fcntl.LOCK_EX)
    events.write(json.dumps({'args':args,'pid':os.getpid()})+'\n')
    events.flush()
if args[0]=='run':
    index=int(args[args.index('--shard-index')+1])
    name=args[args.index('--name')+1]
    if os.environ.get('MOCK_DOCKER_WAIT')=='1':
        marker=root/('active-'+name)
        marker.write_text(str(os.getpid()))
        try:
            while True: time.sleep(10)
        finally:
            marker.unlink(missing_ok=True)
    print('mock container output for shard',index,flush=True)
    sys.exit(9 if str(index)==os.environ.get('MOCK_DOCKER_FAIL') else 0)
if args[:2]==['rm','--force']:
    for name in args[2:]:
        marker=root/('active-'+name)
        if marker.exists():
            try: os.kill(int(marker.read_text()),signal.SIGTERM)
            except ProcessLookupError: pass
    sys.exit(0)
sys.exit('unexpected Docker invocation: '+repr(args))
'''


class ShardContainers(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        base = Path(self.temporary.name)
        self.root = base / 'checkout with spaces'
        self.root.mkdir()
        (self.root / 'target/debug').mkdir(parents=True)
        self.state = base / 'docker-state'
        self.state.mkdir()
        binaries = base / 'bin'
        binaries.mkdir()
        docker = binaries / 'docker'
        docker.write_text('#!' + sys.executable + '\n' + DOCKER)
        docker.chmod(0o755)
        self.env = {**os.environ, 'PATH': str(binaries) + os.pathsep + os.environ.get('PATH', ''),
                    'MOCK_DOCKER_STATE': str(self.state), 'GITHUB_RUN_ID': '12345',
                    'GITHUB_RUN_ATTEMPT': '2', 'RV_CI_IMAGE': 'fixture-environment'}

    def events(self):
        path = self.state / 'events.jsonl'
        return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []

    def run_script(self, arguments=('5', '16', '4'), **extra_env):
        return subprocess.run(['bash', str(SCRIPT), *arguments], cwd=self.root,
                              env={**self.env, **extra_env}, capture_output=True, text=True, timeout=10)

    def test_four_containers_have_disjoint_outputs_and_readonly_shared_binaries(self):
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        events = self.events()
        runs = [event['args'] for event in events if event['args'][0] == 'run']
        self.assertEqual(len(runs), 4)
        indices = {int(args[args.index('--shard-index') + 1]) for args in runs}
        self.assertEqual(indices, {20, 21, 22, 23})
        names = set()
        writable = set()
        for args in runs:
            index = int(args[args.index('--shard-index') + 1])
            names.add(args[args.index('--name') + 1])
            self.assertIn('--rm', args)
            self.assertIn('fixture-environment', args)
            self.assertEqual(args[args.index('--shard-count') + 1], '64')
            mounts = [args[position + 1] for position, value in enumerate(args) if value == '--mount']
            self.assertEqual(mounts, [
                f'type=bind,source={self.root},target=/workspace,readonly',
                f'type=bind,source={self.root}/target/ci-shards/shard-{index},target=/workspace/target',
                f'type=bind,source={self.root}/target/debug,target=/workspace/target/debug,readonly',
            ])
            writable.add(mounts[1])
            command = args[args.index('-c') + 1]
            self.assertIn('scripts/check-vim-reference.py &&', command)
            self.assertIn('scripts/ci-tests.py "$@"', command)
            log = self.root / f'target/ci-shards/shard-{index}/ci-results/container.log'
            self.assertIn(f'shard {index}', log.read_text())
        self.assertEqual(len(writable), 4)
        self.assertEqual(len(names), 4)
        removed = [event['args'][2:] for event in events if event['args'][:2] == ['rm', '--force']]
        self.assertEqual(len(removed), 1)
        self.assertEqual(set(removed[0]), names)

    def test_one_failed_worker_fails_the_job_after_waiting_for_all_workers(self):
        result = self.run_script(MOCK_DOCKER_FAIL='21')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('Shard 21/64 failed', result.stderr)
        self.assertIn('mock container output for shard 21', result.stderr)
        for index in (20, 22, 23):
            self.assertIn(f'Shard {index}/64 passed', result.stdout)
        self.assertEqual(sum(event['args'][0] == 'run' for event in self.events()), 4)
        self.assertTrue(any(event['args'][:2] == ['rm', '--force'] for event in self.events()))

    def test_invalid_shard_configuration_never_launches_a_container(self):
        for arguments in [('0', '0', '4'), ('16', '16', '4'), ('0', '16', '0'),
                          ('-1', '16', '4'), ('word', '16', '4'), ('0', '16')]:
            with self.subTest(arguments=arguments):
                result = self.run_script(arguments)
                self.assertEqual(result.returncode, 2)
        self.assertEqual(self.events(), [])

    def test_termination_fails_the_job_and_removes_every_started_container(self):
        process = subprocess.Popen(['bash', str(SCRIPT), '0', '16', '4'], cwd=self.root,
                                   env={**self.env, 'MOCK_DOCKER_WAIT': '1'},
                                   stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                                   start_new_session=True)
        try:
            deadline = time.monotonic() + 5
            while len(list(self.state.glob('active-*'))) != 4:
                if process.poll() is not None or time.monotonic() >= deadline:
                    self.fail('mock containers did not all start')
                time.sleep(.01)
            process.send_signal(signal.SIGTERM)
            process.communicate(timeout=5)
            self.assertNotEqual(process.returncode, 0)
            events = self.events()
            names = {event['args'][event['args'].index('--name') + 1]
                     for event in events if event['args'][0] == 'run'}
            removed = [event['args'][2:] for event in events if event['args'][:2] == ['rm', '--force']]
            self.assertEqual(len(names), 4)
            self.assertEqual(len(removed), 1)
            self.assertEqual(set(removed[0]), names)
        finally:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            process.communicate()


if __name__ == '__main__':
    unittest.main()
