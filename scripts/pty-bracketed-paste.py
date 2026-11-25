#!/usr/bin/env python3
"""端末の貼り付けを、入力モード・制御文字・履歴を含めてVimと比較する。"""
import fcntl
import json
import os
from pathlib import Path
import pty
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time

from pty_wait import wait_for_exit

ROOT = Path(__file__).resolve().parents[1]
VIM = os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')
START, END = b'\x1b[200~', b'\x1b[201~'
SOURCE = b'alpha\n  beta\ngamma\n'
CASES = [
    ('normal', b'l', b'X\x1bY', b''),
    ('line-endings', b'l', b'X\r\nY\nZ\rW', b''),
    ('insertion', b'li', b'X\x1bY', b'Q\x1b'),
    ('tabs', b':set expandtab\r2G$i', b'A\n\tB', b'C\x1b'),
    ('visual', b'vll', b'X\nY', b''),
    ('visual-line', b'Vj', b'X\nY', b''),
    ('command-line', b':', b's/alpha/ALPHA/', b'\r'),
    ('unfinished-operator', b'd', b'XYZ', b''),
    ('undo', b'l', b'X\nY', b'u'),
    ('repeat', b'l', b'XY', b'.'),
    ('first-column-repeat', b'', b'XY', b'.'),
    ('column-zero-repeat', b'l', b'XY', b'0.'),
    ('visual-repeat', b'vll', b'XY', b'w.'),
    ('replace-character', b'lr', b'XYZ', b''),
    ('mapping', b':nnoremap X dd\r:inoremap X Y\r', b'XXX', b''),
    ('large-paste', b'', b'abcdef\n' * 1800 + b'end', b''),
]


def observe(binary, options, case):
    name, before, payload, after = case
    with tempfile.TemporaryDirectory(prefix='rv-paste-') as directory:
        source = Path(directory) / 'source'
        source.write_bytes(SOURCE)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        original = termios.tcgetattr(slave)
        child = subprocess.Popen(
            [binary, *options, 'source'], cwd=directory, stdin=slave, stdout=slave, stderr=slave,
            env={**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'LC_ALL': 'C.UTF-8'},
        )
        output = bytearray()

        try:
            deadline = time.monotonic() + 10
            while b'alpha' not in bytes(output).replace(b'\x1b[0m', b''):
                assert time.monotonic() < deadline and child.poll() is None, (name, binary, bytes(output[-600:]))
                if select.select([master], [], [], .05)[0]:
                    output.extend(os.read(master, 65536))
            packet = before + START + payload + END + after + b':wq\r'
            while packet:
                packet = packet[os.write(master, packet):]
            assert wait_for_exit(child, master, output, timeout=15) == 0, (name, binary, bytes(output[-600:]))
            assert termios.tcgetattr(slave) == original
            assert b'\x1b[?2004h' in output and b'\x1b[?2004l' in output
            return source.read_bytes()
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)


results = []
output = Path(os.environ.get('RV_PASTE_OBSERVATIONS', ROOT / 'target/pty-bracketed-paste.json'))
for case in CASES:
    native = observe(VIM, ['-Nu', 'NONE', '-N', '-n', '-i', 'NONE'], case)
    rust = observe(ROOT / 'target/debug/rust-vim', ['-u', 'NONE'], case)
    results.append(dict(case=case[0], native=native.hex(), rust=rust.hex()))
    output.write_text(json.dumps(results, indent=2))
    assert rust == native, (case[0], native[:80], rust[:80], len(native), len(rust))
    print(f'bracketed paste: {case[0]} matched', flush=True)
