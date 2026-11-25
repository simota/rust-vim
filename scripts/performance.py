#!/usr/bin/env python3
"""実ptyの個別所要時間と性能ゲート。出力は再集計可能な生データ付きJSON。"""
import argparse
import fcntl
import json
import math
import os
from pathlib import Path
import platform
import pty
import re
import select
import struct
import subprocess
import sys
import tempfile
import termios
import time

SIZE_BYTES = 100_000_000
PROFILES = ('ascii-lines', 'unicode-lines', 'long-line')
METRICS = {'startup': 30_000_000}
METRICS.update({f'open/{profile}': 1_000_000_000 for profile in PROFILES})
METRICS.update({f'input/{profile}/{location}': 16_000_000
                for profile in PROFILES for location in ('start', 'end')})
FRAME = re.compile(rb'\x1b\[\?2026h(.*?)\x1b\[\?2026l', re.DOTALL)
ANSI = re.compile(rb'\x1b\[[0-?]*[ -/]*[@-~]')


def summarize(name, samples, limit_ns):
    if not samples or any(value < 0 for value in samples):
        raise ValueError('nonempty, nonnegative durations required')
    ordered = sorted(samples)
    p99 = ordered[math.ceil(len(ordered) * .99) - 1]
    observed = p99 if name.startswith('input/') else ordered[-1]
    return {'name': name, 'samples_ns': samples, 'count': len(samples),
            'p50_ns': ordered[math.ceil(len(ordered) * .5) - 1],
            'p99_ns': p99, 'max_ns': ordered[-1], 'limit_ns': limit_ns,
            'passed': observed < limit_ns}


def suite_passed(reports):
    names = [report['name'] for report in reports]
    return (len(names) == len(METRICS) and set(names) == set(METRICS)
            and all(report['count'] >= 100 and report['passed'] for report in reports))


def write_fixture(path, profile, size=SIZE_BYTES):
    patterns = {'ascii-lines': b'abcdefghijklmnopqrstuvwxyz0123456789\tABCDEFGHIJKLMNOPQRSTUVWXYZ\n',
                'unicode-lines': '日本語 e\u0301 Rust\tかな 漢字 😀 text\n'.encode(),
                'long-line': b'abcdefghijklmnopqrstuvwxyz0123456789'}
    pattern = patterns[profile]
    prefix = b'BENCH-'
    if size < len(prefix) + 1:
        raise ValueError('fixture too small')
    block = pattern * (1_000_000 // len(pattern))
    remaining = size - len(prefix) - 1
    with path.open('wb') as output:
        output.write(prefix)
        while remaining >= len(block):
            output.write(block)
            remaining -= len(block)
        copies, padding = divmod(remaining, len(pattern))
        output.write(pattern * copies + b' ' * padding + b'\n')
        output.flush()
        os.fsync(output.fileno())
    assert path.stat().st_size == size


class Session:
    def __init__(self, binary, home, path=None):
        self.master, self.slave = pty.openpty()
        fcntl.ioctl(self.slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        self.before = termios.tcgetattr(self.slave)
        self.pending = bytearray()
        self.insert = False
        command = [str(binary)] + ([str(path)] if path else [])
        self.started_ns = time.perf_counter_ns()
        self.process = subprocess.Popen(command, stdin=self.slave, stdout=self.slave,
                                        stderr=self.slave, env={**os.environ,
                                        'TERM': 'xterm-256color', 'HOME': str(home),
                                        'XDG_CONFIG_HOME': str(home)})

    def __enter__(self):
        return self

    def frame(self):
        deadline = time.monotonic() + 30
        while (frame := FRAME.search(self.pending)) is None:
            if self.process.poll() is not None:
                raise RuntimeError(f'editor exited: {self.process.returncode}; {self.pending[-1000:]!r}')
            if time.monotonic() >= deadline:
                raise TimeoutError(f'frame timeout; {self.pending[-1000:]!r}')
            if select.select([self.master], [], [], .1)[0]:
                self.pending.extend(os.read(self.master, 65536))
        content = frame.group(1)
        del self.pending[:frame.end()]
        return content

    def loaded(self):
        while b'BENCH-' not in ANSI.sub(b'', self.frame()):
            pass

    def key(self, key):
        start = time.perf_counter_ns()
        os.write(self.master, key)
        frame = self.frame()
        return time.perf_counter_ns() - start, frame

    def __exit__(self, error_type, error, traceback):
        try:
            if error_type is None:
                if self.insert:
                    self.key(b'\x1b')
                    # 確定したEscapeの描画を待つ。未確定入力の余分なframeは前提にしない。
                os.write(self.master, b':q!\r')
                code = self.process.wait(timeout=30)
                assert code == 0, code
                assert termios.tcgetattr(self.slave) == self.before
        finally:
            if self.process.poll() is None:
                self.process.kill()
                self.process.wait()
            termios.tcsetattr(self.slave, termios.TCSANOW, self.before)
            os.close(self.master)
            os.close(self.slave)


def measure(name, count, binary, directory):
    home = directory / 'home'
    if name == 'startup' or name.startswith('open/'):
        path = None if name == 'startup' else directory / name.split('/')[1]
        samples = []
        for _ in range(count):
            with Session(binary, home, path) as session:
                if path:
                    session.loaded()
                else:
                    session.frame()
                samples.append(time.perf_counter_ns() - session.started_ns)
        return samples
    _, profile, location = name.split('/')
    with Session(binary, home, directory / profile) as session:
        session.loaded()
        if location == 'end':
            session.key(b'G')
            if profile == 'long-line':
                session.key(b'$')
        session.key(b'i')
        session.insert = True
        samples = []
        for index in range(count):
            key = b'X' if index % 2 == 0 else b'\x7f'
            elapsed, frame = session.key(key)
            if key == b'X':
                assert b'X' in ANSI.sub(b'', frame), frame[-1000:]
            samples.append(elapsed)
        return samples


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, default=Path('target/release/rust-vim'))
    parser.add_argument('--samples', type=int, default=100)
    parser.add_argument('--mode', choices=['all', 'startup', 'open', 'input'], default='all')
    parser.add_argument('--profile', choices=PROFILES, default=PROFILES[0])
    parser.add_argument('--location', choices=['start', 'end'], default='start')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--gate', action='store_true')
    args = parser.parse_args()
    if args.samples < 1:
        parser.error('--samples must be positive')
    if not args.binary.is_file():
        parser.error('release binary missing; run cargo build --release --all-features')
    name = args.mode
    if name == 'open':
        name += '/' + args.profile
    if name == 'input':
        name += '/' + args.profile + '/' + args.location
    names = list(METRICS) if name == 'all' else [name]
    reports = []
    with tempfile.TemporaryDirectory(prefix='rust-vim-perf-') as temporary:
        directory = Path(temporary)
        (directory / 'home').mkdir()
        profiles = {metric.split('/')[1] for metric in names if metric != 'startup'}
        for profile in profiles:
            write_fixture(directory / profile, profile)
        for name in names:
            samples = measure(name, args.samples, args.binary.resolve(), directory)
            report = summarize(name, samples, METRICS[name])
            reports.append(report)
            print(f"{name}: p99={report['p99_ns']/1e6:.3f} ms max={report['max_ns']/1e6:.3f} ms", file=sys.stderr, flush=True)
            result = {'size_bytes': SIZE_BYTES, 'terminal_cells': [80, 24],
                      'platform': platform.platform(), 'cache': 'warm', 'metrics': reports,
                      'passed': suite_passed(reports)}
            if args.output:
                args.output.parent.mkdir(parents=True, exist_ok=True)
                args.output.write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result))
    return 0 if not args.gate or result['passed'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
