#!/usr/bin/env python3
"""実ワーカーの入力プレビュー・offset・取消・operator確定を端末で検証。"""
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

root = Path(__file__).resolve().parents[1]
binary = os.environ.get('RV_BIN', root / 'target/debug/rust-vim')
screen_helper = os.environ.get('RV_COMMAND_SCREEN', root / 'target/debug/examples/command-screen')
positions = ((0, 0), (0, 7), (0, 9), (1, 5))
command = [screen_helper, '--cursor-visibility', *(f'--cell={r},{c}' for r, c in positions)]

with tempfile.TemporaryDirectory(prefix='rust-vim-incsearch-pty-') as directory:
    path = Path(directory) / 'input'
    path.write_bytes(b'foo xx foo\nlast old\n')
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
    before = termios.tcgetattr(slave)
    process = subprocess.Popen([binary, str(path)], stdin=slave,
                               stdout=slave, stderr=slave,
                               env={**os.environ, 'TERM': 'xterm-256color', 'NO_COLOR': ''})
    data = bytearray()
    def wait_screen(label, *expected, cursor=None):
        deadline = time.monotonic() + 10
        screen = None
        while True:
            assert process.poll() is None and time.monotonic() < deadline, (label, screen)
            if not select.select([master], [], [], .02)[0]:
                continue
            try:
                data.extend(os.read(master, 65536))
            except OSError as error:
                if error.errno != errno.EIO:
                    raise
                continue
            screen = json.loads(subprocess.check_output(command, input=data))
            cells = dict(zip(positions, screen['cells']))
            if not screen['cursor_visible'] or (cursor is not None and screen['cursor'] != cursor):
                continue
            if all((cells[row, col]['text'], cells[row, col]['fg'], cells[row, col]['bg'])
                   == (character, fg, bg)
                   for row, col, character, fg, bg in expected):
                return

    def send(keys):
        os.write(master, keys)

    def cell(row, col, character='f', style='normal'):
        fg, bg = {'normal': ('Default', 'Default'), 'current': ('Idx(15)', 'Idx(9)'),
                  'search': ('Idx(0)', 'Idx(11)')}[style]
        return row, col, character, fg, bg

    try:
        wait_screen('start', cell(0, 9, 'o'), cursor=[0, 0])
        send(b':set is hls\r/old\rgg0')
        wait_screen('old search', cell(1, 5, 'o', 'search'), cursor=[0, 0])
        send(b'/foo')
        wait_screen('forward preview', cell(0, 7, style='current'), cell(0, 0, style='search'))
        send(b'/e')
        wait_screen('end offset preview', cell(0, 0, style='current'))
        send(b'\r')
        wait_screen('end offset committed', cell(0, 0, style='search'), cursor=[2, 0])
        send(b'?foo')
        wait_screen('backward preview', cell(0, 0, style='current'))
        send(b'\x1b')
        wait_screen('escape cancels preview', cell(0, 0, style='search'), cursor=[2, 0])
        send(b':set nohls\r/foo')
        wait_screen('preview without hlsearch', cell(0, 7, style='current'), cell(0, 0))
        send(b'\x03')
        wait_screen('interrupt cancels preview', cell(0, 7), cursor=[2, 0])
        send(b':set hls\r')
        wait_screen('restore hlsearch', cell(0, 0, style='search'))
        send(b'gg0d/foo')
        wait_screen('operator preview', cell(0, 7, style='current'))
        send(b'\r')
        wait_screen('operator committed', cell(0, 7, ' '), cursor=[0, 0])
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
