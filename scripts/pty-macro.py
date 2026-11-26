#!/usr/bin/env python3
"""マクロの打鍵記録・再生・停止・undoと保存・端末復元を検証する。"""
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


def run(keys, expected, before_escape, after_escape, *, wait_after_interrupt=False):
    with tempfile.TemporaryDirectory(prefix='rust-vim-macro-pty-') as directory:
        path = Path(directory) / 'input.txt'
        path.write_bytes(b'abcdef\n')
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        args = ['target/debug/rust-vim']
        if '\ue000' in keys:
            config = Path(directory) / 'input-protocol.vim'
            config.write_bytes(b'set <M-x>=\x1bx\n')
            args += ['-u',str(config)]
        process = subprocess.Popen([*args, str(path)], stdin=slave,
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
                    os.write(master, b'\x1bx' if key == '\ue000' else key.encode())
                    if key == '\x03' and wait_after_interrupt:
                        deadline = time.monotonic() + 10
                        channel = Path(f'/proc/{process.pid}/wchan')
                        while True:
                            assert process.poll() is None and time.monotonic() < deadline, (keys, data[-1000:])
                            if select.select([master], [], [], .005)[0]:
                                data.extend(os.read(master, 65536))
                            waiting = channel.read_text()
                            queued, = struct.unpack('i', fcntl.ioctl(slave, termios.FIONREAD, struct.pack('i', 0)))
                            if not queued and ('poll' in waiting or 'select' in waiting):
                                break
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


if __name__ == '__main__':
    for keys, expected, before_escape, after_escape in [
            ('qaiXY\x1bq@a', b'XXYYabcdef\n', (1, 3), (1, 2)),
            ('qaxq2@au', b'bcdef\n', (1, 1), (1, 1)),
            ('qaix\x7fY\rZ\x1bq@a', b'Y\nY\nZZabcdef\n', (2, 2), (2, 1)),
            ('qaw@aq0@aiT\x1b', b'abcdeTf\n', (1, 7), (1, 6)),
            ('qapq@aiT\x1b', b'Tabcdef\n', (1, 2), (1, 1)),
            ('qai\ue000Q\x1bq@a', 'øøQQabcdef\n'.encode(), (1, 3), (1, 2)),
            ('qaiX\nY\x1bq@a', b'X\nX\nYYabcdef\n', (2, 2), (2, 1)),
            ('qaix\x08Y\rZ\x1bq@a', b'Y\nY\nZZabcdef\n', (2, 2), (2, 1))]:
        def cursor_token(pos):
            return f'\x1b[{pos[0]};{pos[1]}H\x1b[?25h'.encode()
        run(keys, expected, cursor_token(before_escape), cursor_token(after_escape))
    print('pty macro: 8 raw recording/replay/count/undo/recursive failure/missing put/Alt/Ctrl-J/Ctrl-H cases; saved bytes and terminal restored')
