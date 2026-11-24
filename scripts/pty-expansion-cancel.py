#!/usr/bin/env python3
"""物理Ctrl-Cで進行中の展開を停止し、後続の保存を再開する。"""
import errno
import fcntl
import os
from pathlib import Path
import pty
import select
import struct
import subprocess
import sys
import tempfile
import termios
import time

binary = Path('target/debug/rust-vim').resolve()
option = '--option' in sys.argv
with tempfile.TemporaryDirectory(prefix='rust-vim-cancel-pty-') as directory:
    root = Path(directory)
    (root / 'input').write_bytes('日\n'.encode())
    (root / 'expand.sh').write_text('touch started\nsleep 3\ntouch finished\nprintf candidate\n')
    if option:
        helper = root / 'getent'
        helper.write_text('#!/bin/sh\ntouch started\nsleep 3\ntouch finished\nprintf "slow:x:1:1::/slow:/bin/sh\\n"\n')
        helper.chmod(0o755)
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
    before = termios.tcgetattr(slave)
    process = subprocess.Popen([str(binary), 'input'], cwd=root, stdin=slave,
                               stdout=slave, stderr=slave,
                               env={**os.environ, 'TERM': 'xterm-256color', 'SHELL': '/bin/sh',
                                    'PATH': str(root) + os.pathsep + os.environ.get('PATH', '')})
    data = bytearray()

    def receive():
        if select.select([master], [], [], .02)[0]:
            try:
                data.extend(os.read(master, 65536))
            except OSError as error:
                if error.errno != errno.EIO or process.poll() is None:
                    raise

    def until(predicate, seconds):
        deadline = time.monotonic() + seconds
        while not predicate():
            assert process.poll() is None and time.monotonic() < deadline, data[-1500:]
            receive()

    try:
        until(lambda: '日'.encode() in data, 5)
        normal_cursor = b'\x1b[1;1H\x1b[?25h'
        command_start = len(data)
        os.write(master, b':set sh=~slow/sh | q!\r' if option else b':w `sh expand.sh` | q!\r')
        until(lambda: (root / 'started').exists(), 2)
        until(lambda: normal_cursor in data[command_start:], 2)
        cancel_start = len(data)
        interrupted = time.monotonic()
        os.write(master, b'\x03:w discarded\r')
        until(lambda: normal_cursor in data[cancel_start:], 2)
        os.write(master, b':wq output\r')
        deadline = interrupted + 2
        while process.poll() is None:
            assert time.monotonic() < deadline, data[-1500:]
            receive()
        assert process.wait() == 0, data[-1500:]
        assert (root / 'output').read_bytes() == '日\n'.encode()
        assert (root / 'input').read_bytes() == '日\n'.encode()
        assert not (root / 'candidate').exists()
        assert not (root / 'discarded').exists()
        assert termios.tcgetattr(slave) == before
        # engineが遅い応答だけ捨ててshellを残す実装なら、このmarkerが現れる。
        time.sleep(max(0, interrupted + 3.3 - time.monotonic()))
        assert not (root / 'finished').exists(), 'expansion survived physical Ctrl-C'
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        os.close(master)
        os.close(slave)
print('pty option expansion cancellation: lookup stopped; subsequent save and terminal restoration passed' if option else 'pty expansion cancellation: running shell stopped; subsequent save and terminal restoration passed')
