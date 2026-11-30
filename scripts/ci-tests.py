#!/usr/bin/env python3
"""Run every compatibility check once across isolated CI containers.

The manifest preserves the original CI command arguments. Sharding changes only
where a check runs. No result is cached, sampled, or treated as an allowed failure.
Each container runs its commands sequentially: PTY helpers share diagnostic files
and the Japanese encoder check consumes the decoder check's observation file.
"""
import argparse
from collections import Counter
import hashlib
import json
import math
import os
from pathlib import Path
import shlex
import signal
import subprocess
import sys
import time


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / 'scripts/ci-tests.json'
CASE_SHARDS = {'scripts/pty-ex.py': 16, 'scripts/differential.py': 32,
               'scripts/differential-generated-m2.py': 32}
DEPENDENT_COMMANDS = (
    ('scripts/differential-japanese-codec-units.py',),
    ('scripts/differential-japanese-codec-encode.py',),
)
# Observed step boundaries, not a successful full-suite baseline:
# https://github.com/simota/rust-vim/actions/runs/46393278301/job/141760793634
INITIAL_TIMINGS = {
    'scripts/pty-ex.py': 449.65,
    'scripts/pty-ex-history.py': 181.51,
    'scripts/pty-silent-mapping.py': 161.56,
    'scripts/pty-substitute-confirm-report.py': 110.40,
    'scripts/pty-mapping.py': 95.69,
    'scripts/pty-substitute-confirm.py': 88.32,
    'scripts/differential-scoped-options.py': 48.10,
    'scripts/differential-ambiwidth.py': 25.49,
    'scripts/pty-config-startup.py': 6.24,
}
# Scheduling lower bounds from the unchanged corpus and vim_state's 10 ms
# per-key delivery delay, not measured end-to-end runtimes. Generated M2 shards
# explicitly use one worker, so their weight must include all 275,335 key waits.
ESTIMATED_TIMINGS = {
    'scripts/differential.py': 17_529 * .01,
    'scripts/differential-generated-m2.py': 275_335 * .01,
}
UNKNOWN_WEIGHT = 60.0


def digest(value):
    return hashlib.sha256(json.dumps(value, separators=(',', ':')).encode()).hexdigest()


def command_id(command):
    return shlex.join(command)


def load_manifest(path, root=ROOT):
    commands = json.loads(Path(path).read_text())
    if not isinstance(commands, list) or not commands:
        raise ValueError('manifest must be a nonempty list of command argument lists')
    result = []
    for command in commands:
        if (not isinstance(command, list) or not command
                or any(not isinstance(part, str) or not part or '\0' in part for part in command)):
            raise ValueError(f'invalid command arguments: {command!r}')
        path = Path(command[0])
        if (path.is_absolute() or '..' in path.parts or path.parts[0] != 'scripts'
                or path.suffix != '.py' or not (root / path).is_file()):
            raise ValueError(f'manifest script is missing or outside scripts/: {path}')
        result.append(tuple(command))
    if len(set(result)) != len(result):
        raise ValueError('manifest contains duplicate commands (arguments are part of the identity)')
    return result


def load_timings(path):
    if path is None:
        return {}
    timings = json.loads(Path(path).read_text())
    if not isinstance(timings, dict):
        raise ValueError('timings must map command identities to elapsed seconds')
    for name, seconds in timings.items():
        if (not isinstance(name, str) or isinstance(seconds, bool)
                or not isinstance(seconds, (int, float)) or not math.isfinite(seconds) or seconds < 0):
            raise ValueError(f'invalid timing: {name!r}: {seconds!r}')
    return timings


def expand_commands(commands):
    expanded = []
    for command in commands:
        count = CASE_SHARDS.get(command[0], 1) if len(command) == 1 else 1
        if count == 1:
            expanded.append(command)
        else:
            # Parallelism is already supplied by containers; avoid multiplying
            # generated M2's four internal workers on every shared host CPU.
            extra = ('--workers', '1') if command[0] == 'scripts/differential-generated-m2.py' else ()
            expanded.extend(command + ('--case-shard-index', str(index), '--case-shard-count', str(count)) + extra
                            for index in range(count))
    return expanded


def execution_plan(commands, shard_count, timings=None):
    if shard_count < 1:
        raise ValueError('shard count must be positive')
    if DEPENDENT_COMMANDS[1] in commands and DEPENDENT_COMMANDS[0] not in commands:
        raise ValueError('Japanese encoder check requires the decoder observation check')
    # The default local entry point keeps the original order and command lines,
    # including generated M2's original four internal workers. Case subdivision
    # and its one-worker override are useful only with multiple containers.
    if shard_count == 1:
        return [list(commands)]
    timings = timings or {}
    expanded = expand_commands(commands)
    grouped = []
    for command in expanded:
        if command == DEPENDENT_COMMANDS[1]:
            continue
        if command == DEPENDENT_COMMANDS[0] and DEPENDENT_COMMANDS[1] in expanded:
            grouped.append(list(DEPENDENT_COMMANDS))
        else:
            grouped.append([command])

    def weight(command):
        identity = command_id(command)
        if identity in timings:
            return timings[identity]
        seconds = INITIAL_TIMINGS.get(command[0], ESTIMATED_TIMINGS.get(command[0], UNKNOWN_WEIGHT))
        if '--case-shard-count' in command:
            seconds /= int(command[command.index('--case-shard-count') + 1])
        return seconds

    # Longest-processing-time assignment. Ties keep manifest order, then use the
    # lowest shard index, so every container independently computes the same plan.
    ordered = sorted(enumerate(grouped), key=lambda item: (-sum(map(weight, item[1])), item[0]))
    plan = [[] for _ in range(shard_count)]
    loads = [0.0] * shard_count
    for _, group in ordered:
        index = min(range(shard_count), key=lambda index: (loads[index], index))
        plan[index].extend(group)
        loads[index] += sum(map(weight, group))
    if Counter(command for shard in plan for command in shard) != Counter(expanded):
        raise AssertionError('sharding lost or duplicated a manifest command')
    return plan


def write_json(path, data):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(path.suffix + '.tmp')
    temporary.write_text(json.dumps(data, indent=2, ensure_ascii=False) + '\n')
    temporary.replace(path)


def kill_process_tree(process):
    """Stop descendants before killing them, including PTY children using setsid.

    CI is Linux-only. Freezing each parent before reading /proc prevents it from
    spawning more children while we collect the subtree. A process group alone
    is insufficient because a controlling-terminal child starts a new session.
    """
    pending = [process.pid]
    stopped = []
    while pending:
        pid = pending.pop()
        try:
            os.kill(pid, signal.SIGSTOP)
        except ProcessLookupError:
            continue
        stopped.append(pid)
        # PPid is process-wide, so this also includes children spawned by worker
        # threads. /proc/PID/task/TID/children is absent on some Linux runtimes.
        for stat_path in Path('/proc').glob('[0-9]*/stat'):
            try:
                fields = stat_path.read_text().rsplit(') ', 1)[1].split()
            except FileNotFoundError:
                continue
            if int(fields[1]) == pid:
                pending.append(int(stat_path.parent.name))
    for pid in reversed(stopped):
        try:
            os.kill(pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    process.wait()


def run_command(command, log_path, timeout, root=ROOT):
    started = time.monotonic()
    env = dict(os.environ)
    env.pop('DISPLAY', None)
    env.pop('SESSION_MANAGER', None)
    env['PYTHONUNBUFFERED'] = '1'
    env['PYTHONDONTWRITEBYTECODE'] = '1'
    # All compatibility assertions must run even if the caller set python -O.
    env.pop('PYTHONOPTIMIZE', None)
    log_path = Path(log_path)
    log_path.parent.mkdir(parents=True, exist_ok=True)
    with log_path.open('wb') as log:
        process = subprocess.Popen([sys.executable, *command], cwd=root, env=env,
                                   stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            returncode = process.wait(timeout=timeout)
            status = 'passed' if returncode == 0 else 'failed'
        except subprocess.TimeoutExpired:
            kill_process_tree(process)
            returncode, status = process.returncode, 'timeout'
            log.write(f'\nCI command exceeded {timeout:g} seconds.\n'.encode())
        except BaseException:
            kill_process_tree(process)
            raise
    return {'id': command_id(command), 'argv': list(command), 'status': status,
            'returncode': returncode, 'elapsed_seconds': time.monotonic() - started,
            'log': str(log_path)}


def run_shard(commands, plan, index, output_dir, timeout):
    output_dir = Path(output_dir)
    report_path = output_dir / f'shard-{index:03}.json'
    report = {'version': 1, 'shard_index': index, 'shard_count': len(plan),
              'manifest_sha256': digest(commands), 'plan_sha256': digest(plan),
              'expected_commands': len(plan[index]), 'completed': False, 'results': []}
    started = time.monotonic()
    write_json(report_path, report)
    for number, command in enumerate(plan[index]):
        print(f'[{number + 1}/{len(plan[index])}] RUN {command_id(command)}', flush=True)
        log_path = output_dir / 'logs' / f'{number:04}-{Path(command[0]).stem}.log'
        result = run_command(command, log_path, timeout)
        report['results'].append(result)
        report['elapsed_seconds'] = time.monotonic() - started
        write_json(report_path, report)
        print(f"[{number + 1}/{len(plan[index])}] {result['status'].upper()} "
              f"{result['elapsed_seconds']:.2f}s {command_id(command)}", flush=True)
        if result['status'] != 'passed':
            with log_path.open('rb') as log:
                log.seek(max(0, log_path.stat().st_size - 16000))
                print(log.read().decode(errors='replace'), flush=True)
    report['completed'] = True
    report['elapsed_seconds'] = time.monotonic() - started
    write_json(report_path, report)
    return 0 if all(result['status'] == 'passed' for result in report['results']) else 1


def verify_results(directory, commands, plan):
    expected_shards = set(range(len(plan)))
    seen = set()
    combined = []
    wall_times = []
    paths = sorted(Path(directory).rglob('shard-*.json'))
    for path in paths:
        report = json.loads(path.read_text())
        index = report.get('shard_index')
        if type(index) is not int or index not in expected_shards or index in seen:
            raise ValueError(f'{path}: duplicate or unexpected shard index {index!r}')
        seen.add(index)
        expected = [command_id(command) for command in plan[index]]
        if (report.get('version') != 1 or report.get('shard_count') != len(plan)
                or report.get('manifest_sha256') != digest(commands)
                or report.get('plan_sha256') != digest(plan)
                or report.get('expected_commands') != len(expected)
                or report.get('completed') is not True):
            raise ValueError(f'{path}: incomplete report or mismatched manifest/shard plan')
        results = report.get('results')
        if not isinstance(results, list) or [result.get('id') for result in results] != expected:
            raise ValueError(f'{path}: missing, reordered, or duplicated command results')
        for command, result in zip(plan[index], results):
            elapsed = result.get('elapsed_seconds')
            if (result.get('argv') != list(command) or result.get('status') != 'passed'
                    or type(result.get('returncode')) is not int or result['returncode'] != 0
                    or isinstance(elapsed, bool) or not isinstance(elapsed, (int, float))
                    or not math.isfinite(elapsed) or elapsed < 0):
                raise ValueError(f'{path}: failed or malformed result for {command_id(command)}')
        combined.extend(results)
        elapsed = report.get('elapsed_seconds')
        if (isinstance(elapsed, bool) or not isinstance(elapsed, (int, float))
                or not math.isfinite(elapsed) or elapsed < 0):
            raise ValueError(f'{path}: invalid shard elapsed time')
        wall_times.append(elapsed)
    if seen != expected_shards:
        raise ValueError(f'missing shard reports: {sorted(expected_shards - seen)}')
    expected_commands = commands if len(plan) == 1 else expand_commands(commands)
    if Counter(result['id'] for result in combined) != Counter(map(command_id, expected_commands)):
        raise ValueError('aggregate results do not cover every expanded manifest command exactly once')
    return {'version': 1, 'manifest_sha256': digest(commands), 'plan_sha256': digest(plan),
            'shard_count': len(plan), 'manifest_commands': len(commands),
            'executed_commands': len(combined), 'passed': len(combined),
            'test_seconds_sum': sum(result['elapsed_seconds'] for result in combined),
            'slowest_shard_seconds': max(wall_times, default=0),
            'results': combined}


def interrupted(signum, frame):
    raise KeyboardInterrupt(f'interrupted by signal {signum}')


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--manifest', type=Path, default=MANIFEST)
    parser.add_argument('--shard-index', type=int, default=0)
    parser.add_argument('--shard-count', type=int, default=1)
    parser.add_argument('--jobs', type=int, choices=[1], default=1,
                        help='checks in one container are sequential; use isolated shard containers to parallelize')
    parser.add_argument('--timeout', type=float, default=3600, help='per-command timeout in seconds')
    parser.add_argument('--timings', type=Path, help='command-to-seconds JSON emitted by successful aggregation')
    parser.add_argument('--output-dir', type=Path, default=Path('target/ci-results'))
    listing = parser.add_mutually_exclusive_group()
    listing.add_argument('--list', action='store_true', help='print this shard commands without running them')
    listing.add_argument('--list-json', action='store_true')
    listing.add_argument('--verify-results', type=Path, metavar='DIRECTORY',
                         help='require successful reports for all shards under DIRECTORY')
    args = parser.parse_args(argv)
    if args.shard_count < 1 or not 0 <= args.shard_index < args.shard_count:
        parser.error('require 0 <= shard-index < shard-count and shard-count > 0')
    if not math.isfinite(args.timeout) or args.timeout <= 0:
        parser.error('timeout must be a finite positive number')
    commands = load_manifest(args.manifest)
    plan = execution_plan(commands, args.shard_count, load_timings(args.timings))
    if args.list:
        for command in plan[args.shard_index]:
            print('python3 ' + command_id(command))
        return 0
    if args.list_json:
        print(json.dumps({'shard_index': args.shard_index, 'shard_count': args.shard_count,
                          'commands': plan[args.shard_index]}))
        return 0
    if args.verify_results is not None:
        summary = verify_results(args.verify_results, commands, plan)
        write_json(args.output_dir / 'summary.json', summary)
        write_json(args.output_dir / 'timings.json',
                   {result['id']: result['elapsed_seconds'] for result in summary['results']})
        print(f"Verified {summary['passed']} commands from {summary['manifest_commands']} manifest entries "
              f"across all {summary['shard_count']} shards.")
        return 0
    signal.signal(signal.SIGTERM, interrupted)
    return run_shard(commands, plan, args.shard_index, args.output_dir, args.timeout)


if __name__ == '__main__':
    try:
        raise SystemExit(main())
    except (ValueError, OSError, json.JSONDecodeError) as error:
        print(f'CI runner: {error}', file=sys.stderr)
        raise SystemExit(1)
    except KeyboardInterrupt:
        print('CI runner interrupted; shard is incomplete', file=sys.stderr)
        raise SystemExit(130)
