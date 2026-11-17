#!/usr/bin/env python3
"""undo/redoの端末入力、保存と未変更終了を実行ファイルで検証する。"""
from pty_screen import wait_for_initial_line
import fcntl
import os
from pathlib import Path
import pty
import select
import struct
import subprocess
import tempfile
import termios
import time


def run(keys, expected, save=True):
    with tempfile.TemporaryDirectory(prefix='rust-vim-undo-pty-') as directory:
        path = Path(directory) / 'input.txt'
        path.write_bytes(b'abcdef\n')
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        process = subprocess.Popen(['target/debug/rust-vim', str(path)], stdin=slave,
                                   stdout=slave, stderr=slave,
                                   env={**os.environ, 'TERM': 'xterm-256color'})
        data = bytearray()
        try:
            def wait_token(token):
                deadline = time.monotonic() + 10
                while token not in data:
                    assert time.monotonic() < deadline, data[-1000:]
                    if select.select([master], [], [], .05)[0]:
                        data.extend(os.read(master, 65536))

            wait_for_initial_line(master, data, process, 'abcdef')
            for key in keys:
                if key == '\x1b':
                    wait_token(b'\x1b[1;3H\x1b[?25h')
                    data.clear()
                    os.write(master, b'\x1b')
                    wait_token(b'\x1b[1;2H\x1b[?25h')
                    data.clear()
                else:
                    os.write(master, key.encode())
                    time.sleep(.01)
                    if select.select([master], [], [], 0)[0]:
                        data.extend(os.read(master, 65536))
            os.write(master, b':wq\r' if save else b':q\r')
            deadline = time.monotonic() + 10
            while process.poll() is None:
                assert time.monotonic() < deadline, (keys, save, data[-1200:])
                if select.select([master], [], [], .02)[0]:
                    data.extend(os.read(master, 65536))
            assert process.wait() == 0
            assert path.read_bytes() == expected, (keys, path.read_bytes(), expected)
            assert termios.tcgetattr(slave) == before
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


for keys, expected in [('xxu', b'bcdef\n'), ('xxu\x12', b'cdef\n'),
                       ('iXY\x1bu', b'abcdef\n'), ('iXY\x1bu\x12', b'XYabcdef\n'),
                       ('xxuxg-', b'cdef\n'), ('xxuxg-g+', b'cdef\n')]:
    run(keys, expected)
run('iXY\x1bu', b'abcdef\n', save=False)
print('pty undo: 7 typed undo/redo/branch cases, saved contents and clean :q; terminal restored')
