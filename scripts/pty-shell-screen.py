#!/usr/bin/env python3
"""外部コマンドの前後で出力する端末コードを固定Vimと照合する。"""
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
BINARY = Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve()
OUTPUT = Path(os.environ.get('RV_SHELL_SCREEN_OBSERVATIONS', ROOT / 'target/shell-screen-pty.json'))
ENTER = b'\x1b[?1049h'
LEAVE = b'\x1b[?1049l'
CSI = re.compile(rb'\x1b\[[0-?]*[ -/]*[@-~]')
PROMPT = b'Press ENTER or type command to continue'
CASES = [
    ('default', b'', (True, True, False, False)),
    ('empty-leave', b':set t_te=\r', (False, True, False, False)),
    ('empty-enter', b':set t_ti=\r', (True, False, False, False)),
    ('empty-both', b':set t_te= t_ti=\r', (False, False, False, False)),
    ('custom', b':set t_te=LEAVE_MARK t_ti=ENTER_MARK\r', (False, False, True, True)),
    ('reset', b':set t_te=LEAVE_MARK t_ti=ENTER_MARK\r:set t_te& t_ti&\r',
     (True, True, False, False)),
]


def observe(name, config, native):
    with tempfile.TemporaryDirectory(prefix='rv-shell-screen-') as directory:
        target = Path(directory) / 'original'
        target.write_bytes(b'alpha\nnext\n')
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)

        def own_terminal():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        args = [VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else [
            str(BINARY), '-u', 'NONE', '-i', 'NONE',
        ]
        process = subprocess.Popen(
            args + [target.name], stdin=slave, stdout=slave, stderr=slave,
            preexec_fn=own_terminal, cwd=directory,
            env={**os.environ, 'SHELL': '/bin/sh', 'TERM': 'xterm-256color'},
        )
        raw = bytearray()

        def wait(predicate):
            deadline = time.monotonic() + 10
            while not predicate():
                if process.poll() is not None:
                    assert predicate(), (name, native, process.returncode, bytes(raw[-1000:]))
                    return
                assert time.monotonic() < deadline, (name, native, bytes(raw[-1000:]))
                if select.select([master], [], [], .02)[0]:
                    raw.extend(os.read(master, 65536))

        try:
            wait(lambda: b'alpha' in CSI.sub(b'', raw))
            os.write(master, config + b':!echo child-marker\r')
            wait(lambda: PROMPT in raw)
            child = raw.rfind(b'child-marker')
            command = raw.rfind(b':!echo', 0, child)
            assert 0 <= command < child, (name, native, bytes(raw[-1000:]))
            running = bytes(raw[command:child])
            acknowledge = len(raw)
            os.write(master, b'\r\x0c')
            wait(lambda: b'alpha' in CSI.sub(b'', raw[acknowledge:]))
            resumed = bytes(raw[acknowledge:])
            os.write(master, b'x:wq\r')
            wait(lambda: process.poll() is not None)
            return {
                'codes': (LEAVE in running, ENTER in resumed,
                          b'LEAVE_MARK' in running, b'ENTER_MARK' in resumed),
                'saved': list(target.read_bytes()),
                'exit': process.returncode,
                'restored': termios.tcgetattr(slave) == before,
            }
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


records = []
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
for name, config, expected in CASES:
    native = observe(name, config, True)
    rust = observe(name, config, False)
    assert native == {
        'codes': expected, 'saved': list(b'lpha\nnext\n'), 'exit': 0, 'restored': True,
    }, (name, native)
    records.append({'name': name, 'native': native, 'rust': rust})
    OUTPUT.write_text(json.dumps(records))
    print(name, [key for key in native if native[key] != rust[key]], flush=True)
assert all(record['native'] == record['rust'] for record in records)
