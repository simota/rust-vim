#!/usr/bin/env python3
"""端末を意図的に消去し、Ctrl-Lと: redr! が元の画面を再構成することを確かめる。"""
import fcntl
import json
import os
from pathlib import Path
import pty
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time

from pty_wait import wait_for_exit

ROOT = Path(__file__).resolve().parents[1]
DECODER = ROOT / 'target/debug/examples/command-screen'
VIM = os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')
TEXT = 'alpha\nwide日本語 line\nlast\n'


def observe(binary, arguments):
    with tempfile.TemporaryDirectory(prefix='rv-full-redraw-') as directory:
        source = Path(directory) / 'source'
        source.write_text(TEXT)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        original = termios.tcgetattr(slave)
        child = subprocess.Popen(
            [binary, *arguments, 'source'], cwd=directory, stdin=slave, stdout=slave, stderr=slave,
            env={**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'LC_ALL': 'C.UTF-8'},
        )
        output = bytearray()

        def await_screen(predicate):
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and child.poll() is None:
                if select.select([master], [], [], .05)[0]:
                    output.extend(os.read(master, 65536))
                state = json.loads(subprocess.check_output([DECODER, '--full'], input=bytes(output), timeout=5))
                if predicate(state):
                    return state
            raise AssertionError((binary, state['cursor'], [''.join(row) for row in state['grid'][:4]]))

        try:
            await_screen(lambda s: ''.join(s['grid'][2]).startswith('last'))
            os.write(master, b'2G')
            original_screen = await_screen(lambda s: s['cursor'] == [0, 1])
            body = original_screen['grid'][:23]
            for keys in (b'\x0c', b':redr!\r'):
                os.write(slave, b'\x1b[2J\x1b[Hdamage')
                await_screen(lambda s: ''.join(s['grid'][0]).startswith('damage'))
                os.write(master, keys)
                await_screen(lambda s: s['cursor'] == [0, 1] and s['grid'][:23] == body)
            os.write(master, b':q!\r')
            assert wait_for_exit(child, master, output, timeout=10) == 0
            assert termios.tcgetattr(slave) == original
            assert source.read_text() == TEXT
            return body
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)


assert observe(VIM, ['-Nu', 'NONE', '-N', '-n', '-i', 'NONE']) == observe(
    ROOT / 'target/debug/rust-vim', ['-u', 'NONE'],
)
print('full redraw: Ctrl-L and :redr! repaired the terminal in both editors')
