#!/usr/bin/env python3
"""分割ウィンドウを操作し、本文・カーソル・共有マークを固定Vimと照合する。"""
import errno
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

ROOT = Path(__file__).resolve().parents[1]
DECODER = ROOT / 'target/debug/examples/command-screen'
VIM = os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')
OUTPUT = Path(os.environ.get('RV_WINDOW_NAV_OBSERVATIONS', ROOT / 'target/pty-window-navigation.json'))
SOURCE = b'alpha\n  beta\ncharlie\n  delta\ndelta again\n'
CASES = {
    'window-batch': (
        (b':split\r', (0, 0)),
        (b':windo setlocal number | 3\r', (4, 14)),
        (b':1wincmd w\r', (4, 2)),
    ),
    'tab-window-batch': (
        (b':tabnew source\r', (0, 1)),
        (b':tabdo windo setlocal number | 3\r', (4, 3)),
        (b':tabfirst\r', (4, 3)),
    ),
    'shared-mark': (
        (b'2G$', (5, 1)),
        (b':split\r', (5, 1)),
        (b'4Gma', (2, 3)),
        (b'\x17w', (5, 13)),
        (b'`a', (2, 15)),
        (b'gg', (0, 12)),
        (b'\x17W', (2, 3)),
        (b'\x17p', (0, 12)),
    ),
    'nested-directions': (
        (b':split\r', (0, 0)),
        (b':vsplit\r', (0, 0)),
        (b'\x17l', (41, 0)),
        (b'\x17j', (0, 12)),
        (b'\x17k', (0, 0)),
        (b':2wincmd w\r', (41, 0)),
        (b':wincmd p\r', (0, 0)),
    ),
    'rotate-and-exchange': (
        (b':split\r', (0, 0)),
        (b'4G', (2, 3)),
        (b'\x17r', (2, 14)),
        (b':1wincmd x\r', (0, 12)),
        (b':wincmd R\r', (0, 0)),
        (b'\x17p', (2, 14)),
    ),
    'exchange-columns': (
        (b':vsplit\r', (0, 0)),
        (b'3G', (0, 2)),
        (b'\x17x', (0, 0)),
        (b'\x17p', (40, 2)),
        (b':wincmd R\r', (0, 2)),
    ),
    'line-deletion': (
        (b'5G$', (10, 4)),
        (b':split\r', (10, 4)),
        (b'3G', (0, 2)),
        (b':1delete\r', (2, 0)),
        (b':wincmd w\r', (10, 15)),
    ),
    'shared-reload': (
        (b'5G$', (10, 4)),
        (b':split\r', (10, 4)),
        (b'3G', (0, 2)),
        (b':edit!\r', (0, 1)),
        (b':wincmd w\r', (3, 13)),
    ),
}


def observe(case, steps, native):
    with tempfile.TemporaryDirectory(prefix='rv-window-nav-') as directory:
        root = Path(directory)
        source = root / 'source'
        source.write_bytes(SOURCE)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        original = termios.tcgetattr(slave)
        arguments = ([VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native
                     else [ROOT / 'target/debug/rust-vim', '-u', 'NONE'])
        child = subprocess.Popen(
            [*arguments, 'source'], cwd=root, stdin=slave, stdout=slave, stderr=slave,
            env={**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'LC_ALL': 'C.UTF-8'},
        )
        raw = bytearray()
        stage = 'startup'

        def receive():
            if select.select([master], [], [], .05)[0]:
                try:
                    raw.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO or child.poll() is None:
                        raise

        def screen():
            return json.loads(subprocess.check_output([DECODER, '--full'], input=bytes(raw), timeout=5))

        def await_screen(predicate):
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and child.poll() is None:
                receive()
                state = screen()
                if predicate(state):
                    for _ in range(3):
                        receive()
                    state = screen()
                    if predicate(state):
                        return state
            state = screen()
            raise AssertionError((case, stage, native, state['cursor'], [''.join(row) for row in state['grid']]))

        try:
            await_screen(lambda state: ''.join(state['grid'][0]).startswith('alpha'))
            snapshots = []
            for keys, position in steps:
                stage = repr(keys)
                if case == 'shared-reload' and keys == b':edit!\r':
                    source.write_bytes(b'alpha\nbeta\n')
                os.write(master, keys)
                def ready(state):
                    if state['cursor'] != list(position):
                        return False
                    if keys == b':split\r':
                        return ''.join(state['grid'][12]).startswith('alpha')
                    if keys == b':vsplit\r':
                        return ''.join(state['grid'][0][41:]).startswith('alpha')
                    return True
                state = await_screen(ready)
                snapshots.append(dict(keys=keys.decode('ascii'), body=state['grid'][:23], cursor=state['cursor']))
            for _ in range(3 if case == 'nested-directions' else 2):
                os.write(master, b':q!\r')
                for _ in range(4):
                    if child.poll() is None:
                        receive()
            assert child.wait(timeout=10) == 0
            assert termios.tcgetattr(slave) == original
            assert source.read_bytes() == (b'alpha\nbeta\n' if case == 'shared-reload' else SOURCE)
            return snapshots
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)


observations = []
for case, steps in CASES.items():
    native = observe(case, steps, True)
    rust = observe(case, steps, False)
    differences = [a['keys'] for a, b in zip(native, rust, strict=True) if a != b]
    observations.append(dict(case=case, native=native, rust=rust, differences=differences))
    OUTPUT.write_text(json.dumps(observations))
    print(case, differences, flush=True)
assert not any(row['differences'] for row in observations)
