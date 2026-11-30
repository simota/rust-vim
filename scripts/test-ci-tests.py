#!/usr/bin/env python3
"""Verify CI inventory preservation, isolated sharding, and fail-closed aggregation."""
from collections import Counter
import contextlib
import copy
import importlib.util
import io
import json
import os
from pathlib import Path
import signal
import sys
import tempfile
import time
import unittest
from unittest import mock


path = Path(__file__).with_name('ci-tests.py')
spec = importlib.util.spec_from_file_location('ci_tests', path)
ci = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ci)


class Inventory(unittest.TestCase):
    def test_manifest_preserves_the_original_508_commands_and_arguments(self):
        # Snapshot of every post-build python3 command in ci.sh at 533259363c967fce.
        # Update deliberately when changing the reviewed compatibility inventory.
        commands = ci.load_manifest(ci.MANIFEST)
        self.assertEqual(len(commands), 508)
        self.assertEqual(ci.digest(commands),
                         '5bd7926ffc46da4e1c6e88505f46ac7b1133e0540c6d3dabd8c36e57a6fbca6c')
        for command in [
            ('scripts/differential-filename-substitution.py', '--bytes'),
            ('scripts/pty-expansion-cancel.py', '--option'),
            ('scripts/differential-native-case.py', 'capture'),
            ('scripts/differential-native-case.py', 'visual'),
            ('scripts/differential-shell-unicode.py', '--verify-reference-build'),
        ]:
            self.assertIn(command, commands)

    def test_every_command_has_exactly_one_shard_at_every_supported_scale(self):
        commands = ci.load_manifest(ci.MANIFEST)
        for count in (1, 16, 64, 600):
            with self.subTest(count=count):
                expected = Counter(commands if count == 1 else ci.expand_commands(commands))
                plan = ci.execution_plan(commands, count)
                self.assertEqual(Counter(command for shard in plan for command in shard), expected)
                self.assertEqual(plan, ci.execution_plan(commands, count))
                consumer_shard = next(shard for shard in plan if ci.DEPENDENT_COMMANDS[1] in shard)
                if count == 1:
                    self.assertLess(consumer_shard.index(ci.DEPENDENT_COMMANDS[0]),
                                    consumer_shard.index(ci.DEPENDENT_COMMANDS[1]))
                else:
                    self.assertEqual(consumer_shard.index(ci.DEPENDENT_COMMANDS[0]) + 1,
                                     consumer_shard.index(ci.DEPENDENT_COMMANDS[1]))

    def test_default_local_execution_keeps_original_order_and_generated_worker_count(self):
        commands = ci.load_manifest(ci.MANIFEST)
        self.assertEqual(ci.execution_plan(commands, 1), [commands])
        self.assertEqual(ci.execution_plan(commands, 1, {'scripts/pty-ex.py': 99999}), [commands])
        self.assertEqual(commands[-1], ('scripts/differential-generated-m2.py',))

    def test_case_shards_are_complete_and_disjoint(self):
        for script, count in ci.CASE_SHARDS.items():
            commands = ci.expand_commands([(script,)])
            self.assertEqual(len(commands), count)
            self.assertEqual({int(command[2]) for command in commands}, set(range(count)))
            self.assertTrue(all(command[3:5] == ('--case-shard-count', str(count)) for command in commands))

    def test_known_long_case_shards_are_not_concentrated_in_one_container(self):
        # M2 alone has 2,753.35 seconds of intentional key pacing with one worker.
        # Treating every expanded command as 60/32 seconds underweights that work.
        self.assertGreater(ci.ESTIMATED_TIMINGS['scripts/differential-generated-m2.py'], 2700)
        self.assertGreater(ci.ESTIMATED_TIMINGS['scripts/differential.py'], 175)
        plan = ci.execution_plan(ci.load_manifest(ci.MANIFEST), 64)
        for script, maximum in [('scripts/differential-generated-m2.py', 1),
                                ('scripts/pty-ex.py', 1), ('scripts/differential.py', 2)]:
            with self.subTest(script=script):
                counts = [sum(command[0] == script for command in shard) for shard in plan]
                self.assertEqual(sum(counts), ci.CASE_SHARDS[script])
                self.assertLessEqual(max(counts), maximum)

    def test_a_new_manifest_command_is_never_filtered_out(self):
        commands = [('scripts/future-check.py', '--new-option')]
        self.assertEqual([command for shard in ci.execution_plan(commands, 64) for command in shard], commands)

    def test_missing_dependency_and_invalid_inventory_are_rejected(self):
        with self.assertRaisesRegex(ValueError, 'requires'):
            ci.execution_plan([ci.DEPENDENT_COMMANDS[1]], 2)
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'scripts').mkdir()
            (root / 'scripts/check.py').write_text('')
            manifest = root / 'manifest.json'
            for value in ([], {}, [['scripts/missing.py']], [['../check.py']],
                          [['scripts/check.py'], ['scripts/check.py']], [['scripts/check.py', 42]]):
                with self.subTest(value=value):
                    manifest.write_text(json.dumps(value))
                    with self.assertRaises(ValueError):
                        ci.load_manifest(manifest, root)
            manifest.write_text(json.dumps([['scripts/check.py'], ['scripts/check.py', '--bytes']]))
            self.assertEqual(len(ci.load_manifest(manifest, root)), 2)

    def test_timing_input_cannot_silently_poison_the_plan(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'timings.json'
            for value in ([], {'x': -1}, {'x': True}, {'x': float('nan')}, {'x': '1'}):
                path.write_text(json.dumps(value))
                with self.assertRaises(ValueError):
                    ci.load_timings(path)
            path.write_text(json.dumps({'scripts/check.py': 0.0}))
            self.assertEqual(ci.load_timings(path), {'scripts/check.py': 0.0})

    def test_list_only_does_not_execute_tests(self):
        with mock.patch.object(ci, 'run_command', side_effect=AssertionError('must not execute')):
            with contextlib.redirect_stdout(io.StringIO()) as output:
                self.assertEqual(ci.main(['--shard-count', '64', '--shard-index', '3', '--list-json']), 0)
            listing = json.loads(output.getvalue())
            self.assertEqual(listing['shard_index'], 3)
            self.assertEqual(listing['shard_count'], 64)
            self.assertTrue(listing['commands'])


class Execution(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        (self.root / 'scripts').mkdir()

    def script(self, name, source):
        relative = 'scripts/' + name + '.py'
        (self.root / relative).write_text(source)
        return (relative,)

    def test_exit_code_log_arguments_and_assertions_are_preserved(self):
        command = self.script('check',
                              'import os,sys\nassert __debug__\n'
                              'assert "DISPLAY" not in os.environ\n'
                              'assert "SESSION_MANAGER" not in os.environ\n'
                              'print(repr(sys.argv[1:]), flush=True)\nraise SystemExit(7)\n')
        log = self.root / 'check.log'
        with mock.patch.dict(os.environ, {'PYTHONOPTIMIZE': '2', 'DISPLAY': ':99', 'SESSION_MANAGER': 'test'}):
            result = ci.run_command(command + ('literal ; $(echo no)',), log, 5, self.root)
        self.assertEqual(result['status'], 'failed')
        self.assertEqual(result['returncode'], 7)
        self.assertIn("['literal ; $(echo no)']", log.read_text())

    @unittest.skipUnless(sys.platform == 'linux', 'CI PTY teardown uses Linux /proc')
    def test_timeout_kills_children_in_separate_sessions(self):
        command = self.script('timeout',
                              'import pathlib,subprocess,sys,time\n'
                              'child=subprocess.Popen([sys.executable,"-c","import time; time.sleep(60)"], '
                              'start_new_session=True)\n'
                              'pathlib.Path("child.pid").write_text(str(child.pid))\n'
                              'time.sleep(60)\n')
        result = ci.run_command(command, self.root / 'timeout.log', .5, self.root)
        self.assertEqual(result['status'], 'timeout')
        self.assertNotEqual(result['returncode'], 0)
        pid = int((self.root / 'child.pid').read_text())
        stat = Path(f'/proc/{pid}/stat')
        # A killed orphan may remain a zombie until the container's init reaps it.
        for _ in range(100):
            if not stat.exists() or stat.read_text().split(') ', 1)[1].startswith('Z'):
                break
            time.sleep(.01)
        else:
            os.kill(pid, signal.SIGKILL)
            self.fail('detached child survived the command timeout')

    def test_one_failure_does_not_skip_remaining_manifest_commands(self):
        failed = self.script('fail', 'print("failure detail")\nraise SystemExit(3)\n')
        passed = self.script('pass', 'print("remaining check ran")\n')
        commands = [failed, passed]
        actual_runner = ci.run_command
        with mock.patch.object(ci, 'run_command', side_effect=lambda command, log, timeout:
                               actual_runner(command, log, timeout, self.root)):
            with contextlib.redirect_stdout(io.StringIO()):
                code = ci.run_shard(commands, [commands], 0, self.root / 'results', 5)
        self.assertEqual(code, 1)
        report = json.loads((self.root / 'results/shard-000.json').read_text())
        self.assertTrue(report['completed'])
        self.assertEqual([result['status'] for result in report['results']], ['failed', 'passed'])
        with self.assertRaisesRegex(ValueError, 'failed'):
            ci.verify_results(self.root / 'results', commands, [commands])


class Aggregation(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.commands = [('scripts/first.py',), ('scripts/second.py', '--bytes')]
        self.plan = ci.execution_plan(self.commands, 2)
        self.reports = []
        for index, commands in enumerate(self.plan):
            report = {'version': 1, 'shard_index': index, 'shard_count': 2,
                      'manifest_sha256': ci.digest(self.commands), 'plan_sha256': ci.digest(self.plan),
                      'expected_commands': len(commands), 'completed': True, 'elapsed_seconds': 1.5,
                      'results': [{'id': ci.command_id(command), 'argv': list(command), 'status': 'passed',
                                   'returncode': 0, 'elapsed_seconds': 1.0, 'log': 'check.log'} for command in commands]}
            self.reports.append(report)
            ci.write_json(self.root / f'container-{index}/shard-{index:03}.json', report)

    def verify(self):
        return ci.verify_results(self.root, self.commands, self.plan)

    def test_success_requires_every_shard_and_every_command(self):
        result = self.verify()
        self.assertEqual(result['passed'], 2)
        self.assertEqual(result['executed_commands'], 2)
        self.assertEqual(result['test_seconds_sum'], 2)

    def test_single_shard_aggregation_accepts_the_original_unsplit_commands(self):
        commands = [('scripts/pty-ex.py',), ('scripts/differential-generated-m2.py',)]
        plan = ci.execution_plan(commands, 1)
        report = {'version': 1, 'shard_index': 0, 'shard_count': 1,
                  'manifest_sha256': ci.digest(commands), 'plan_sha256': ci.digest(plan),
                  'expected_commands': 2, 'completed': True, 'elapsed_seconds': 2,
                  'results': [{'id': ci.command_id(command), 'argv': list(command), 'status': 'passed',
                               'returncode': 0, 'elapsed_seconds': 1, 'log': 'check.log'} for command in commands]}
        with tempfile.TemporaryDirectory() as directory:
            ci.write_json(Path(directory) / 'shard-000.json', report)
            summary = ci.verify_results(directory, commands, plan)
        self.assertEqual(summary['executed_commands'], 2)

    def test_missing_or_duplicate_shards_cannot_pass(self):
        path = self.root / 'container-0/shard-000.json'
        saved = path.read_text()
        path.unlink()
        with self.assertRaisesRegex(ValueError, 'missing shard'):
            self.verify()
        path.write_text(saved)
        (self.root / 'shard-duplicate.json').write_text(saved)
        with self.assertRaisesRegex(ValueError, 'duplicate'):
            self.verify()

    def test_partial_stale_edited_and_failed_results_cannot_pass(self):
        path = self.root / 'container-0/shard-000.json'
        for mutation in [
            lambda report: report.update(completed=False),
            lambda report: report.update(manifest_sha256='old'),
            lambda report: report.update(plan_sha256='different'),
            lambda report: report.update(results=[]),
            lambda report: report['results'].append(copy.deepcopy(report['results'][0])),
            lambda report: report['results'][0].update(argv=['scripts/wrong.py']),
            lambda report: report['results'][0].update(status='failed'),
            lambda report: report['results'][0].update(status='timeout'),
            lambda report: report['results'][0].update(returncode=1),
            lambda report: report['results'][0].update(returncode=False),
            lambda report: report['results'][0].update(elapsed_seconds=float('nan')),
        ]:
            report = copy.deepcopy(self.reports[0])
            mutation(report)
            ci.write_json(path, report)
            with self.subTest(report=report):
                with self.assertRaises(ValueError):
                    self.verify()


if __name__ == '__main__':
    unittest.main()
