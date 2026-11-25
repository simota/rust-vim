#!/usr/bin/env python3
"""同じ端末でKittyのCtrl-Iと通常のTabを別々にマッピングする。"""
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
PUSH, POP = b'\x1b[>1u', b'\x1b[<1u'

with tempfile.TemporaryDirectory(prefix='rv-kitty-') as directory:
    root = Path(directory)
    source = root / 'source'
    source.write_text('alpha\n')
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
    original = termios.tcgetattr(slave)
    child = subprocess.Popen(
        [ROOT / 'target/debug/rust-vim', '-u', 'NONE', 'source'],
        cwd=root, stdin=slave, stdout=slave, stderr=slave,
        env={**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'LC_ALL': 'C.UTF-8'},
    )
    output = bytearray()

    try:
        deadline = time.monotonic() + 10
        while b'alpha' not in bytes(output).replace(b'\x1b[0m', b''):
            assert time.monotonic() < deadline and child.poll() is None
            if select.select([master], [], [], .05)[0]:
                output.extend(os.read(master, 65536))
        assert PUSH in output
        os.write(master, b':nnoremap <C-i> iC<Esc>\r:nnoremap <Tab> iT<Esc>\r')
        os.write(master, b'\x1b[105;5u\x1b[120;1:3u\t\x1b[9u:wq\r')
        assert wait_for_exit(child, master, output, timeout=10) == 0
        assert source.read_text() == 'TTCalpha\n', source.read_bytes()
        updates = re.findall(rb'\x1b\[(?:>1|<1)u', output)
        assert updates == [PUSH, POP], updates
        assert termios.tcgetattr(slave) == original
        print('kitty: distinct Ctrl-I/Tab, ignored release, restored keyboard mode')
    finally:
        if child.poll() is None:
            child.kill()
            child.wait()
        os.close(master)
        os.close(slave)
