#!/usr/bin/env python3
"""Mainのreadonly保存拒否と強制解除を実PTYで検証する。W10の待機は別項目。"""
import fcntl
import itertools
import json
import os
import pty
import re
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
rows = []

def run(mode, explicit, force, native):
    with tempfile.TemporaryDirectory(prefix='rv-readonly-main-') as directory:
        source = Path(directory) / 'source'
        source.write_bytes(b'abc\n')
        source.chmod(mode)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        def own():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)
        args = ([shutil.which('vim'), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else [str(ROOT / 'target/debug/rust-vim'), '-u', 'NONE']) + [str(source)]
        process = subprocess.Popen(args, stdin=slave, stdout=slave, stderr=slave, preexec_fn=own, env={**os.environ, 'TERM': 'xterm-256color'})
        raw = bytearray()
        def pump(duration):
            end = time.monotonic() + duration
            while time.monotonic() < end:
                if select.select([master], [], [], min(.01, max(0, end - time.monotonic())))[0]:
                    raw.extend(os.read(master, 65536))
        def wait(predicate):
            end = time.monotonic() + 10
            while not predicate():
                if process.poll() is not None:
                    assert predicate(), bytes(raw[-1500:])
                    return
                assert time.monotonic() < end, bytes(raw[-1500:])
                pump(.02)
        plain = lambda data: re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', data)
        try:
            wait(lambda: b'abc' in plain(raw))
            if explicit:
                os.write(master, b':set ro\r')
                pump(.15)
            write_start = len(raw)
            os.write(master, b':w!\r' if force else b':w\r')
            pump(.3)
            start = len(raw)
            os.write(master, b':set ro?\r')
            wait(lambda: re.search(rb'(?<!\S)(?:no)?readonly(?!\S)', plain(raw[start:])))
            e45 = b'E45' in plain(raw[write_start:])
            expected_error = not force and (explicit or mode == 0o444)
            assert e45 == expected_error, (mode, explicit, force, native, bytes(raw[write_start:]))
            writable_seen = b'noreadonly' in plain(raw[start:])
            expected_readonly = not force and (explicit or mode == 0o444)
            assert writable_seen == (not expected_readonly), (mode, explicit, force, native, bytes(raw[start:]))
            os.write(master, b':q!\r')
            wait(lambda: process.poll() is not None)
            result = {'exit': process.wait(), 'e45': e45, 'readonly': not writable_seen,
                      'saved': list(source.read_bytes()), 'restored': termios.tcgetattr(slave) == before}
            assert result['exit'] == 0 and result['restored'] and result['saved'] == list(b'abc\n'), result
            return result
        finally:
            Path('/tmp/rust-vim-file-readonly-pty-last.json').write_text(json.dumps({'mode': mode, 'explicit': explicit, 'force': force, 'native': native, 'raw': list(raw)}))
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)

for mode, explicit, force in itertools.product([0o644, 0o444], [False, True], [False, True]):
    row = {'mode': mode, 'explicit': explicit, 'force': force}
    rows.append(row)
    try:
        row['native'] = run(mode, explicit, force, True)
        row['rust'] = run(mode, explicit, force, False)
        assert row['native'] == row['rust'], row
    finally:
        Path('/tmp/rust-vim-file-readonly-pty.json').write_text(json.dumps(rows, indent=2))
    print('Readonly Main', oct(mode), explicit, force, 'E45/options/bytes/termios matched', flush=True)
assert len(rows) == 8
