#!/usr/bin/env python3
"""実ワーカー経由の検索色、無効化、編集後の再走査、保存と端末復元。"""
import errno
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

with tempfile.TemporaryDirectory(prefix='rust-vim-hlsearch-') as directory:
    path = Path(directory) / 'input'
    path.write_bytes('foo xx foo\n日\tfoo\nlast\n'.encode())
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
    before = termios.tcgetattr(slave)
    process = subprocess.Popen(['target/debug/rust-vim', str(path)], stdin=slave,
                               stdout=slave, stderr=slave,
                               env={**os.environ, 'TERM': 'xterm-256color', 'NO_COLOR': ''})
    data = bytearray()
    def wait_token(token):
        deadline = time.monotonic() + 10
        while token not in data:
            assert process.poll() is None and time.monotonic() < deadline, (token, data[-2000:])
            if select.select([master], [], [], .02)[0]:
                try:
                    data.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO:
                        raise
    def send(keys):
        data.clear()
        os.write(master, keys)
    def colored(row, col, character):
        return f'\x1b[{row};{col}H\x1b[0m\x1b[38;5;0m\x1b[48;5;11m{character}'.encode()
    try:
        wait_token(b'\x1b[1;10H\x1b[0mo')
        send(b':set hls\r/foo\r')
        wait_token(colored(1, 1, 'f'))
        wait_token(colored(1, 8, 'f'))
        wait_token(colored(2, 9, 'f'))
        send(b':set nohls\r')
        wait_token(b'\x1b[1;1H\x1b[0mf')
        send(b':set hls\r')
        wait_token(colored(1, 8, 'f'))
        send(b'iX')
        wait_token(colored(1, 9, 'f'))
        send(b'\x1b')
        wait_token(b'\x1b[1;8H\x1b[?25h')
        send(b'/\\(\r')
        wait_token(b'\x1b[1;1H\x1b[0mf')
        send(b':wq\r')
        deadline = time.monotonic() + 10
        while process.poll() is None:
            assert time.monotonic() < deadline
            if select.select([master], [], [], .02)[0]:
                try:
                    data.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO:
                        raise
        assert process.returncode == 0
        assert path.read_bytes() == 'foo xx Xfoo\n日\tfoo\nlast\n'.encode()
        assert termios.tcgetattr(slave) == before
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        os.close(master)
        os.close(slave)
print('pty hlsearch: worker colors/off/on/edit/error/save; terminal restored')
