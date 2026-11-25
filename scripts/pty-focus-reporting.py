#!/usr/bin/env python3
"""フォーカス通知を編集キーから分離し、終了時に端末を復元する。"""
import fcntl
import os
from pathlib import Path
import pty
import re
import select
import struct
import subprocess
import tempfile
import termios
import time

from pty_wait import wait_for_exit

ROOT = Path(__file__).resolve().parents[1]
ENABLE, DISABLE = b'\x1b[?1004h', b'\x1b[?1004l'

with tempfile.TemporaryDirectory(prefix='rv-focus-') as directory:
    source = Path(directory) / 'source'
    source.write_text('alpha\n')
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
    original = termios.tcgetattr(slave)
    child = subprocess.Popen(
        [ROOT / 'target/debug/rust-vim', '-u', 'NONE', 'source'],
        cwd=directory, stdin=slave, stdout=slave, stderr=slave,
        env={**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'LC_ALL': 'C.UTF-8'},
    )
    output = bytearray()
    try:
        deadline = time.monotonic() + 10
        while b'alpha' not in bytes(output).replace(b'\x1b[0m', b''):
            assert time.monotonic() < deadline and child.poll() is None
            if select.select([master], [], [], .05)[0]:
                output.extend(os.read(master, 65536))
        os.write(master, b'\x1b[I\x1b[Oil\x1b[I\x1b[Ox\x1b:wq\r')
        assert wait_for_exit(child, master, output, timeout=10) == 0
        assert source.read_text() == 'lxalpha\n'
        assert re.findall(rb'\x1b\[\?1004[hl]', output) == [ENABLE, DISABLE]
        assert termios.tcgetattr(slave) == original
        print('focus reporting: notifications stayed out of Normal and Insert typeahead')
    finally:
        if child.poll() is None:
            child.kill()
            child.wait()
        os.close(master)
        os.close(slave)
