#!/usr/bin/env python3
"""起動と編集の描画を同期出力で囲み、端末属性が戻ることを確認する。"""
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
FRAME = re.compile(rb'\x1b\[\?2026h(.*?)\x1b\[\?2026l', re.DOTALL)

with tempfile.TemporaryDirectory(prefix='rv-sync-output-') as directory:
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

    def await_frame(predicate):
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline and child.poll() is None:
            if any(predicate(frame) for frame in FRAME.findall(output)):
                return
            if select.select([master], [], [], .05)[0]:
                output.extend(os.read(master, 65536))
        raise AssertionError((child.poll(), bytes(output[-600:])))

    try:
        await_frame(lambda frame: b'alpha' in frame.replace(b'\x1b[0m', b''))
        os.write(master, b'iX\x1b')
        await_frame(lambda frame: b'X' in frame)
        os.write(master, b':q!\r')
        assert wait_for_exit(child, master, output, timeout=10) == 0
        markers = re.findall(rb'\x1b\[\?2026([hl])', output)
        assert len(markers) >= 4
        assert markers == [b'h', b'l'] * (len(markers) // 2)
        assert termios.tcgetattr(slave) == original
        assert source.read_text() == 'alpha\n'
        print(f'synchronized output: {len(markers) // 2} balanced updates')
    finally:
        if child.poll() is None:
            child.kill()
            child.wait()
        os.close(master)
        os.close(slave)
