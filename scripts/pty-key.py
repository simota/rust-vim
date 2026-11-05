#!/usr/bin/env python3
"""Altと単独Escapeの分類を実行ファイルのpty経路で検証する。"""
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

with tempfile.TemporaryDirectory(prefix='rust-vim-key-') as directory:
    path = Path(directory) / 'new.txt'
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
        receive(b'~')
        data.clear()
        os.write(master, b'iA')
        receive(b'A')
        data.clear()
        os.write(master, b'\x1bxB')
        receive(b'B')
        data.clear()
        os.write(master, b'\x1b')
        receive(b'\x1b[1;2H')
        data.clear()
        os.write(master, b'x')
        receive(b'\x1b[1;2H\x1b[0m ')
        os.write(master, b':wq\r')
        assert process.wait(timeout=10) == 0
        assert path.read_bytes() == b'A\n'
        assert termios.tcgetattr(slave) == before
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        os.close(master)
        os.close(slave)
print('pty key: Alt-x preserves Insert; timed Escape enables x; :wq saved A')
