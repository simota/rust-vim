#!/usr/bin/env python3
"""通常・引用Tabと自動折り返しの保存を基準Vimの実端末経路と比較する。"""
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
    ('tab', b'AB\n', b':set et\rA\t\x1b', b'AB      \n'),
    ('quoted-tab', b'AB\n', b':set et\rA\x16\t\x1b', b'AB\t\n'),
    ('quoted-decimal', b'AB\n', b':set et\rA\x16009\x1b', b'AB\t\n'),
    ('quote-repeat', b'AB\n', b':set et\ri\x16\t\x1b.', b'\t\tAB\n'),
    ('binary', b'AB\n', b':set et\r:set bin\rA\t\x1b:set nobin\rA\t\x1b', b'AB\t        \n'),
    ('plain', b'red blue\n', b':set tw=8\rA green yellow\x1b', b'red blue\ngreen\nyellow\n'),
    ('comment', b'// hello\n', b':set tw=8\rAred blue green\x1b', b'// hellored\n// blue\n// green\n'),
    ('wrap-binary', b'red blue\n', b':set tw=8 bin\rA green\x1b:set nobin\rA yellow\x1b',
     b'red blue\ngreen\nyellow\n'),
    ('unicode', '日本e\u0301\t中\n'.encode(), b':set tw=8\rAred blue green yellow\x1b',
     '日本e\u0301\n中red\nblue\ngreen\nyellow\n'.encode()),
    ('number', b'red\n', b':set wm=68 number\rA blue green yellow\x1b',
     b'red\nblue\ngreen\nyellow\n'),
    ('undo-repeat', b'red blue\n', b':set tw=8\rA green yellow\x1bu.',
     b'red blue\ngreen\nyellow\n'),
    ('raw-payload', b'ab \xffcd zz\n', b':edit! ++bin body\r:set tw=8\rA xx yy\x1b',
     b'ab\n\xffcd\nzz xx yy\n'),
    ('raw-middle', b'abc def \xffsuffix\n', b':edit! ++bin body\r:set tw=6\r0wwiAA BB CC \x1b',
     b'abc\ndef AA\nBB CC \xffsuffix\n'),
    ('modeline-wrap', b'vim: tw=8 et\nred blue\n', b':set modeline\r:edit! body\rGA green yellow\x1b',
     b'vim: tw=8 et\nred blue\ngreen\nyellow\n'),
    ('modeline-binary', b'vim: tw=8 et\nred blue\n', b':set modeline\r:edit! ++bin body\rGA green yellow\x1b',
     b'vim: tw=8 et\nred blue green yellow\n'),
    ('modeline-stop', b'vim: nomodeline:tw=8:et\nred blue\nvim: tw=20\n',
     b':set modeline tw=0\r:edit! body\r2GA green yellow\x1b',
     b'vim: nomodeline:tw=8:et\nred blue\ngreen\nyellow\nvim: tw=20\n'),
]
for key, sequence in [
    ('up', b'\x1b[A'), ('right', b'\x1b[C'), ('f2', b'\x1bOQ'),
    ('shift-tab', b'\x1b[Z'), ('delete', b'\x1b[3~'), ('home', b'\x1bOH'),
    ('page-up', b'\x1b[5~'), ('ctrl-left', b'\x1b[1;5D'),
]:
    quoted = b':set et\ri\x16' + sequence + b'X\x1b'
    cases.append(('quote-' + key, b'AB\n', quoted, sequence + b'XAB\n'))
    cases.append(('quote-' + key + '-repeat', b'AB\n', quoted + b'.', sequence * 2 + b'XXAB\n'))

for prefix_name, prefix in [('ctrl-v', b'\x16'), ('ctrl-shift-v', b'\x1b[86;6u')]:
    for label, sequence, decoded in [
        ('ctrl-a', b'\x1b[97;5u', b'\x01'),
        ('shift-a', b'\x1b[97;2u', b'a'),
        ('alt-a', b'\x1b[97;3u', 'á'.encode()),
        ('ctrl-a-long', b'\x1b[27;5;97~', b'\x01'),
    ]:
        name = f'{prefix_name}-{label}'
        quoted = b'i' + prefix + sequence + b'X\x1b'
        inserted = decoded if prefix_name == 'ctrl-v' else sequence
        cases.append((name, b'AB\n', quoted, inserted + b'XAB\n'))
        cases.append((name + '-repeat', b'AB\n', quoted + b'.', inserted * 2 + b'XXAB\n'))

rows = []
try:
    with tempfile.TemporaryDirectory() as directory:
        for name, initial, keys, expected in cases:
            for side, command in commands.items():
                case = Path(directory) / (name + '-' + side)
                case.mkdir()
                (case / 'body').write_bytes(initial)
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
                    assert (case / 'body').read_bytes() == initial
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
