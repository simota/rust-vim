#!/usr/bin/env python3
"""カウント付き挿入とドットの端末入力・保存・端末復元を検証する。"""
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


def run(keys, expected, before_escape, after_escape):
    with tempfile.TemporaryDirectory(prefix='rust-vim-repeat-pty-') as directory:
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
                    wait_token(before_escape)
                    data.clear()
                    os.write(master, b'\x1b')
                    wait_token(after_escape)
                    data.clear()
                else:
                    os.write(master, key.encode())
                    time.sleep(.01)
                    if select.select([master], [], [], 0)[0]:
                        data.extend(os.read(master, 65536))
            os.write(master, b':wq\r')
            deadline = time.monotonic() + 10
            while process.poll() is None:
                assert time.monotonic() < deadline, (keys, data[-1200:])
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


for keys, expected, before_escape, after_escape in [
        ('3iXY\x1b2.', b'XYXYXXYXYYabcdef\n', (1, 3), (1, 6)),
        ('2O\x1b.', b'\n\n\n\nabcdef\n', (1, 1), (2, 1)),
        ('c$XY\x1b2.', b'XY\n', (1, 3), (1, 2)),
        ('3iXY\x1b.u', b'XYXYXYabcdef\n', (1, 3), (1, 6))]:
    def cursor_token(pos):
        return f'\x1b[{pos[0]};{pos[1]}H\x1b[?25h'.encode()
    run(keys, expected, cursor_token(before_escape), cursor_token(after_escape))
print('pty repeat: 4 counted insert/open-line/repeat/count override/failure/undo cases; saved bytes and terminal restored')
