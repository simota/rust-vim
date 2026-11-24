#!/usr/bin/env python3
"""ファイルを実際に開いて編集し、:wqで元の形式を保って保存する。"""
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

fixtures = [("日本\r\n".encode(), "X日本\r\n".encode(), b':wq\r'),
            ("日本".encode(), "X日本".encode(), b':wq\r'),
            ("日本\n".encode('cp932'), "X日本\n".encode('cp932'), b':wq\r'),
            ("日本".encode(), "X日本".encode(), b':wq!\r'),
            ("日本\r\n".encode(), "X日本\r\n".encode(), b':wq ++ff=mac ++fileformat=\r')]
for index, (original, expected, command) in enumerate(fixtures):
    with tempfile.TemporaryDirectory(prefix='rust-vim-save-') as directory:
        path = Path(directory) / 'input.txt'
        path.write_bytes(original)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        process = subprocess.Popen(['target/debug/rust-vim', str(path)], stdin=slave,
                                   stdout=slave, stderr=slave,
                                   env={**os.environ, 'TERM': 'xterm-256color'})
        data = bytearray()

        def receive(token):
            deadline = time.monotonic() + 10
            while token not in data:
                assert time.monotonic() < deadline, (token, data)
                if select.select([master], [], [], .05)[0]:
                    data.extend(os.read(master, 65536))

        try:
            receive('日'.encode())
            data.clear()
            os.write(master, b'iX')
            receive(b'X')
            data.clear()
            os.write(master, b'\x1b')
            receive(b'\x1b[1;1H')
            if index == 3:
                path.write_bytes(b'external change')
                data.clear()
                os.write(master, b':w\r')
                receive('外'.encode())
                assert path.read_bytes() == b'external change'
                assert process.poll() is None
            os.write(master, command)
            assert process.wait(timeout=10) == 0
            assert path.read_bytes() == expected, (original, path.read_bytes())
            assert termios.tcgetattr(slave) == before
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)
print('pty save: 5 edit/:wq byte and terminal restoration checks passed, including empty ++fileformat')
