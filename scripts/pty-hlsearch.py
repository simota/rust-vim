#!/usr/bin/env python3
"""実ワーカー経由の検索色、無効化、編集後の再走査、保存と端末復元。"""
import errno
import fcntl
import json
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
    binary = os.environ.get('RV_BIN', 'target/debug/rust-vim')
    process = subprocess.Popen([binary, '-u', 'NONE', str(path)], stdin=slave,
                               stdout=slave, stderr=slave,
                               env={**os.environ, 'TERM': 'xterm-256color', 'NO_COLOR': ''})
    data = bytearray()
    def wait_screen(*expected, cursor=None):
        deadline = time.monotonic() + 10
        command = ['target/debug/examples/command-screen', '--cursor-visibility']
        command += [f'--cell={row},{col}' for row, col, *_ in expected]
        screen = None
        while True:
            assert process.poll() is None and time.monotonic() < deadline, (expected, cursor, screen)
            if not select.select([master], [], [], .02)[0]:
                continue
            try:
                data.extend(os.read(master, 65536))
            except OSError as error:
                if error.errno != errno.EIO:
                    raise
                continue
            screen = json.loads(subprocess.check_output(command, input=data, timeout=10))
            if not screen['cursor_visible'] or (cursor is not None and screen['cursor'] != cursor):
                continue
            cells = [(cell['text'], cell['fg'], cell['bg']) for cell in screen.get('cells', [])]
            if cells == [cell[2:] for cell in expected]:
                return
    def send(keys):
        os.write(master, keys)
    def cell(row, col, character='f', highlighted=False):
        fg, bg = ('Idx(0)', 'Idx(11)') if highlighted else ('Default', 'Default')
        return row, col, character, fg, bg
    try:
        wait_screen(cell(0, 9, 'o'), cursor=[0, 0])
        send(b':set hls\r/foo\r')
        wait_screen(cell(0, 0, highlighted=True), cell(0, 7, highlighted=True),
                    cell(1, 8, highlighted=True), cursor=[7, 0])
        send(b':set nohls\r')
        wait_screen(cell(0, 0))
        send(b':set hls\r')
        wait_screen(cell(0, 7, highlighted=True))
        send(b'iX')
        wait_screen(cell(0, 7, 'X'), cell(0, 8, highlighted=True))
        send(b'\x1b')
        wait_screen(cursor=[7, 0])
        send(b'/\\(\r')
        wait_screen(cell(0, 0))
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
