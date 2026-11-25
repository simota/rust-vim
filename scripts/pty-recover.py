#!/usr/bin/env python3
"""Rustの障害注入テストが作った実バックアップを起動時検出し、復元・編集する。"""
import fcntl
import codecs
import unicodedata
import os
from pathlib import Path
import pty
import re
import select
import struct
import subprocess
import sys
import termios
import time

binary, path = sys.argv[1:]
master, slave = pty.openpty()
fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
before = termios.tcgetattr(slave)
process = subprocess.Popen([binary, path], stdin=slave, stdout=slave, stderr=slave,
                           env={**os.environ, 'TERM': 'xterm-256color'})
data = bytearray()
class Screen:
    def __init__(self):
        self.cells = [[' '] * 80 for _ in range(24)]
        self.row = self.col = 0
        self.pending = ''
        self.decoder = codecs.getincrementaldecoder('utf-8')()

    def feed(self, data):
        self.pending += self.decoder.decode(data)
        while self.pending:
            if self.pending.startswith('\x1bP'):
                end = self.pending.find('\x1b\\', 2)
                if end == -1:
                    break
                self.pending = self.pending[end + 2:]
                continue
            if self.pending.startswith('\x1b'):
                match = re.match(r'\x1b\[([0-?]*)([ -/]*)([@-~])', self.pending)
                if not match:
                    break
                params, _, command = match.groups()
                if command in ('H', 'f'):
                    coords = [int(value or '1') for value in params.split(';')]
                    self.row = coords[0] - 1
                    self.col = (coords[1] if len(coords) > 1 else 1) - 1
                elif command == 'J' and params == '2':
                    self.cells = [[' '] * 80 for _ in range(24)]
                self.pending = self.pending[match.end():]
                continue
            char, self.pending = self.pending[0], self.pending[1:]
            if char == '\r':
                self.col = 0
            elif char == '\n':
                self.row += 1
            elif unicodedata.combining(char):
                self.cells[min(self.row, 23)][max(0, self.col - 1)] += char
            elif char >= ' ':
                width = 2 if unicodedata.east_asian_width(char) in ('W', 'F') else 1
                if self.col >= 80:
                    self.col = 0
                    self.row += 1
                row = self.cells[min(self.row, 23)]
                row[min(self.col, 79)] = char
                if width == 2 and self.col + 1 < 80:
                    row[self.col + 1] = ''
                self.col += width

    def text(self):
        return '\n'.join(''.join(row) for row in self.cells).encode()


screen = Screen()


def receive(token, plain=True):
    deadline = time.monotonic() + 10
    while token not in (screen.text() if plain else data):
        assert time.monotonic() < deadline, (token, data[-1000:])
        assert process.poll() is None, process.returncode
        if select.select([master], [], [], .05)[0]:
            chunk = os.read(master, 65536)
            data.extend(chunk)
            screen.feed(chunk)


try:
    receive(b'original')
    receive(b':recover')
    before_quit = Path(path).read_bytes()
    data.clear()
    os.write(master, b':q\r')
    receive(b'E37: No write since last change (add ! to override)')
    assert process.poll() is None
    assert Path(path).read_bytes() == before_quit
    data.clear()
    os.write(master, b':recover\r')
    receive('元ファイルを復元しました'.encode())
    assert Path(path).read_bytes().startswith(b'original\r\n')
    data.clear()
    os.write(master, b'iX')
    receive(b'X')
    data.clear()
    os.write(master, b'\x1b')
    receive(b'\x1b[1;1H', False)
    os.write(master, b':wq\r')
    assert process.wait(timeout=10) == 0
    assert termios.tcgetattr(slave) == before
finally:
    if process.poll() is None:
        process.kill()
        process.wait()
    os.close(master)
    os.close(slave)
print('pty recovery: detected backup, refused q, recovered original inode, edited and saved CRLF')
