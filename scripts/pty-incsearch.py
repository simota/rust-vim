#!/usr/bin/env python3
"""実ワーカーの入力プレビュー・offset・取消・operator確定を端末で検証。"""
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

with tempfile.TemporaryDirectory(prefix='rust-vim-incsearch-pty-') as directory:
    path = Path(directory) / 'input'
    path.write_bytes(b'foo xx foo\nlast old\n')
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
    def color(row, col, current, character='f'):
        fg, bg = (15, 9) if current else (0, 11)
        return f'\x1b[{row};{col}H\x1b[0m\x1b[38;5;{fg}m\x1b[48;5;{bg}m{character}'.encode()
    try:
        wait_token(b'\x1b[1;10H\x1b[0mo')
        send(b':set is hls\r/old\rgg0')
        wait_token(color(2, 6, False, 'o'))
        send(b'/foo')
        wait_token(color(1, 8, True))
        wait_token(color(1, 1, False))
        send(b'/e')
        wait_token(color(1, 1, True))
        send(b'\r')
        wait_token(b'\x1b[1;3H\x1b[?25h')
        wait_token(color(1, 1, False))
        send(b'?foo')
        wait_token(color(1, 1, True))
        send(b'\x1b')
        wait_token(b'\x1b[1;3H\x1b[?25h')
        wait_token(color(1, 1, False))
        send(b':set nohls\r/foo')
        wait_token(color(1, 8, True))
        wait_token(b'\x1b[1;1H\x1b[0mf')
        send(b'\x03')
        wait_token(b'\x1b[1;8H\x1b[0mf')
        wait_token(b'\x1b[1;3H\x1b[?25h')
        send(b':set hls\r')
        wait_token(color(1, 1, False))
        send(b'gg0d/foo')
        wait_token(color(1, 8, True))
        send(b'\r')
        wait_token(b'\x1b[1;1H\x1b[?25h')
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
        assert path.read_bytes() == b'foo\nlast old\n'
        assert termios.tcgetattr(slave) == before
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        os.close(master)
        os.close(slave)
print('pty incsearch: worker preview/offset/Enter/Escape/nohls/Ctrl-C/operator/save; terminal restored')
