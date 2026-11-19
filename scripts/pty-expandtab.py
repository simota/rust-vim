#!/usr/bin/env python3
"""通常・引用Tabの挿入と保存を基準Vimの実端末経路と比較する。"""
from pathlib import Path
import fcntl
import json
import os
import pty
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time

root = Path(__file__).resolve().parents[1]
output = Path(os.environ.get('RV_EXPANDTAB_PTY_OBSERVATIONS', root / 'target/expandtab-pty.json'))
native = os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')
assert native, 'Vim 8.2 is required'
commands = {
    'native': [native, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-c', 'set nofixeol'],
    'rust': [str(root / 'target/debug/rust-vim'), '-u', 'NONE'],
}
cases = [
    ('tab', b':set et\rA\t\x1b', b'AB      \n'),
    ('quoted-tab', b':set et\rA\x16\t\x1b', b'AB\t\n'),
    ('quoted-decimal', b':set et\rA\x16009\x1b', b'AB\t\n'),
    ('quote-repeat', b':set et\ri\x16\t\x1b.', b'\t\tAB\n'),
    ('binary', b':set et\r:set bin\rA\t\x1b:set nobin\rA\t\x1b', b'AB\t        \n'),
]
rows = []
try:
    with tempfile.TemporaryDirectory() as directory:
        for name, keys, expected in cases:
            for side, command in commands.items():
                case = Path(directory) / (name + '-' + side)
                case.mkdir()
                (case / 'body').write_bytes(b'AB\n')
                master, slave = pty.openpty()
                fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
                original = termios.tcgetattr(slave)
                process = subprocess.Popen([*command, 'body'], cwd=case, stdin=slave, stdout=slave,
                                           stderr=slave, env={**os.environ, 'TERM': 'xterm-256color', 'LC_ALL': 'C.UTF-8'})
                row = {'case': name, 'side': side, 'expected': list(expected)}
                rows.append(row)
                raw = bytearray()
                try:
                    deadline = time.monotonic() + 10
                    while b'~' not in raw:
                        assert process.poll() is None and time.monotonic() < deadline
                        if select.select([master], [], [], 0.05)[0]:
                            raw.extend(os.read(master, 65536))
                    os.write(master, keys + b':wq! copy\r')
                    while process.poll() is None:
                        assert time.monotonic() < deadline
                        if select.select([master], [], [], 0.05)[0]:
                            raw.extend(os.read(master, 65536))
                    file = case / 'copy'
                    row.update(exit=process.returncode, restored=termios.tcgetattr(slave) == original,
                               saved=list(file.read_bytes()) if file.exists() else None)
                    assert row['exit'] == 0 and row['restored'] and row['saved'] == row['expected'], row
                    assert (case / 'body').read_bytes() == b'AB\n'
                finally:
                    row['tail'] = list(raw[-1024:])
                    if process.poll() is None:
                        process.kill()
                        process.wait()
                    os.close(master)
                    os.close(slave)
finally:
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(rows, indent=2))
print(len(rows) // 2, 'paired PTY cases passed')
