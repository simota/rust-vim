#!/usr/bin/env python3
"""隔離したX11と実行ファイルのpty経路でクリップボードを読み書きする。"""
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

fixtures = [
    ('UTF8_STRING', b'XY', b'aXYbc\nx\n'),
    ('UTF8_STRING', b'XY\n', b'abc\nXY\nx\n'),
    ('_VIMENC_TEXT', b'\0utf-8\0XY\n', b'aXY\nbc\nx\n'),
    ('_VIMENC_TEXT', b'\x02utf-8\0X\nY\n', b'aXbc\nxY\n'),
    ('_VIMENC_TEXT', b'\0cp932\0' + '日本'.encode('cp932'), 'a日本bc\nx\n'.encode()),
    ('UTF8_STRING', b'Z' * 1048576, b'a' + b'Z' * 1048576 + b'bc\nx\n'),
]
with tempfile.TemporaryDirectory(prefix='rust-vim-pty-clipboard-') as temporary:
    temp = Path(temporary)
    with (temp / 'log').open('wb') as log:
        server = subprocess.Popen(['Xvfb', '-displayfd', '1', '-nolisten', 'tcp', '-ac'], stdout=subprocess.PIPE, stderr=log)
        assert select.select([server.stdout], [], [], 5)[0]
        display = ':' + server.stdout.readline().decode().strip()
        env = {**os.environ, 'DISPLAY': display, 'XAUTHORITY': str(temp / 'no-authority'), 'TERM': 'xterm-256color'}
        try:
            for index, (target, data, expected) in enumerate(fixtures):
                path = temp / str(index); path.write_bytes(b'abc\nx\n')
                subprocess.run(['xclip', '-selection', 'clipboard', '-target', target, '-in'], input=data,
                               env=env, stdout=log, stderr=log, check=True, timeout=5)
                master, slave = pty.openpty()
                fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
                before = termios.tcgetattr(slave)
                process = subprocess.Popen(['target/debug/rust-vim', str(path)], stdin=slave, stdout=slave, stderr=slave, env=env)
                output = bytearray()
                try:
                    deadline = time.monotonic() + 10
                    while b'~' not in output:
                        assert time.monotonic() < deadline, ('startup', index, output[-1000:])
                        if select.select([master], [], [], .05)[0]: output.extend(os.read(master, 65536))
                    # 読み取り中の:wqも同じ入力キューで保留され、完了後の内容を保存する。
                    os.write(master, b'"+p:wq\r')
                    deadline = time.monotonic() + 15
                    while process.poll() is None:
                        assert time.monotonic() < deadline, ('save timeout', index, output[-1000:])
                        if select.select([master], [], [], .05)[0]: output.extend(os.read(master, 65536))
                    assert process.returncode == 0, output[-1000:]
                    assert path.read_bytes() == expected, ('saved text', index, path.stat().st_size, len(expected))
                    assert termios.tcgetattr(slave) == before
                finally:
                    if process.poll() is None: process.kill(); process.wait()
                    os.close(master); os.close(slave)
        finally:
            server.terminate(); server.wait(timeout=5); server.stdout.close()
print('pty clipboard: 6 asynchronous reads, queued :wq, typed rows, cp932 and 1 MiB saved; terminal restored')
