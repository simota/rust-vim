#!/usr/bin/env python3
"""実ファイルのワーカー読み込み、復号と画面反映をptyで検証する。"""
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

from pty_wait import wait_for_exit

for original, visible in [("読込\r\nsecond\r\n".encode(), "読".encode()),
                          ("日本".encode('cp932'), "日".encode())]:
    with tempfile.TemporaryDirectory(prefix='rust-vim-load-') as directory:
        path = Path(directory) / 'input.txt'
        path.write_bytes(original)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        process = subprocess.Popen(['target/debug/rust-vim', str(path)], stdin=slave,
                                   stdout=slave, stderr=slave,
                                   env={**os.environ, 'TERM': 'xterm-256color'})
        try:
            deadline = time.monotonic() + 10
            output = bytearray()
            while visible not in output:
                assert time.monotonic() < deadline, output
                assert process.poll() is None, process.returncode
                if select.select([master], [], [], .05)[0]:
                    output.extend(os.read(master, 65536))
            os.write(master, b':q\r')
            assert wait_for_exit(process, master, output, timeout=5) == 0
            assert path.read_bytes() == original
            assert termios.tcgetattr(slave) == before
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)
print('pty load: UTF-8/CRLF and CP932 displayed; original bytes and terminal preserved')
