#!/usr/bin/env python3
"""空バッファ/空行の保存とundoを、実ptyのVimと保存バイト列で比較する。"""
import fcntl
import os
from pathlib import Path
import pty
import re
import select
import struct
import subprocess
import tempfile
import termios
import time


ANSI = re.compile(rb'\x1b\[[0-?]*[ -/]*[@-~]')

CASES = [
    ('empty-twice', None, '', ''),
    ('undo-new', None, 'iX\x1b', 'u'),
    ('undo-blank', b'\n', 'iX\x1b', 'u'),
    ('delete-line', b'X\n', None, 'dd'),
    ('delete-char', b'X\n', None, 'x'),
    ('undo-delete', b'X\n', None, 'ddu'),
    ('redo-delete', b'X\n', None, 'ddu\x12'),
    ('insert-after-empty-save', None, '', 'iX\x1b'),
    ('undo-redo-blank', b'\n', 'iX\x1b', 'u\x12u'),
    ('branch-empty', b'X\n', None, 'dduxg-'),
    ('branch-empty-line', b'X\n', None, 'dduxg-g+'),
    ('empty-put-lines', None, None, 'yyp'),
    ('bom-delete-lines', b'\xef\xbb\xbfX\n', None, 'dd'),
    ('cp932-delete-lines', '日\n'.encode('cp932'), None, 'dd'),
]


def saved_bytes(binary, fixture):
    name, initial, prefix, suffix = fixture
    reference = binary == 'vim'
    with tempfile.TemporaryDirectory(prefix='rust-vim-empty-') as directory:
        path = Path(directory) / 'file'
        if initial is not None:
            path.write_bytes(initial)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        command = [binary] + (['-u', 'NONE', '-N', '-n', '-i', 'NONE'] if reference else []) + [str(path)]
        process = subprocess.Popen(command, stdin=slave, stdout=slave, stderr=slave,
                                   env={**os.environ, 'TERM': 'xterm-256color', 'LANG': 'C.UTF-8'})
        output = bytearray()

        def receive():
            if select.select([master], [], [], .02)[0]:
                output.extend(os.read(master, 65536))

        def wait_token(token, *, plain_text=False):
            deadline = time.monotonic() + 10
            while token not in (ANSI.sub(b'', output) if plain_text else output):
                assert time.monotonic() < deadline, (binary, name, bytes(output[-1000:]))
                receive()

        def send(keys):
            for key in keys:
                if key == '\x1b' and not reference:
                    wait_token(b'\x1b[1;2H\x1b[?25h')
                    output.clear()
                    os.write(master, b'\x1b')
                    wait_token(b'\x1b[1;1H\x1b[?25h')
                    output.clear()
                else:
                    os.write(master, key.encode())
                    time.sleep(.05 if key == '\x1b' else .01)

        try:
            wait_token(b'~' if reference else b'\x1b[?25h')
            output.clear()
            if prefix is not None:
                send(prefix + ':w\r')
                wait_token(b'written', plain_text=True)
                output.clear()
            send(suffix + ':wq\r')
            deadline = time.monotonic() + 10
            while process.poll() is None:
                assert time.monotonic() < deadline, (binary, name, bytes(output[-1000:]))
                receive()
            assert process.wait() == 0
            assert termios.tcgetattr(slave) == before
            return path.read_bytes()
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


if __name__ == '__main__':
    version = subprocess.check_output(['vim', '--version'], text=True).splitlines()[0]
    assert version.startswith('VIM - Vi IMproved 8.2 '), version
    for fixture in CASES:
        expected = saved_bytes('vim', fixture)
        actual = saved_bytes('target/debug/rust-vim', fixture)
        assert actual == expected, (fixture[0], expected, actual)
    print(f'empty-buffer differential: {len(CASES)} saved byte sequences matched Vim 8.2; undo/redo, branches, BOM, cp932 and terminal restoration passed')
