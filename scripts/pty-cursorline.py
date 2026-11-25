#!/usr/bin/env python3
"""分割、フォーカス移動、現在行と行番号欄の端末属性を固定Vimと照合する。"""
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
VIM = os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')
SOURCE = b'alpha\nbeta\ngamma\ndelta\n'
SAMPLES = [(row, col) for row in range(4) for col in (0, 2, 3, 4, 16, 41, 43, 44, 45, 59)]
def line_cells(row, pane=None):
    return [(y, x) for y, x in SAMPLES if y == row
            and (pane is None or (x < 40) == (pane == 'left'))]


STEPS = [
    (b':set number cursorline\r', (4, 0), line_cells(0)),
    (b'2G', (4, 1), line_cells(1)),
    (b':vsplit\r', (4, 1), line_cells(1)),
    (b'3G', (4, 2), line_cells(2, 'left') + line_cells(1, 'right')),
    (b':setlocal nocursorline\r', (4, 2), line_cells(1, 'right')),
    (b'\x17w', (45, 1), line_cells(1, 'right')),
]


def observe(binary, native):
    with tempfile.TemporaryDirectory(prefix='rv-cursorline-') as directory:
        root = Path(directory)
        source = root / 'source'
        source.write_bytes(SOURCE)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        original = termios.tcgetattr(slave)
        args = ['-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else ['-u', 'NONE']
        env = {**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'LC_ALL': 'C.UTF-8'}
        env.pop('NO_COLOR', None)
        child = subprocess.Popen(
            [binary, *args, 'source'], cwd=root, env=env, stdin=slave, stdout=slave, stderr=slave,
        )
        decoder = [ROOT / 'target/debug/examples/command-screen', '--underline']
        decoder.extend(f'--cell={row},{col}' for row, col in SAMPLES)
        raw = bytearray()

        def receive():
            if select.select([master], [], [], .05)[0]:
                try:
                    raw.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO or child.poll() is None:
                        raise

        def await_screen(predicate, stage):
            state = None
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and child.poll() is None:
                receive()
                state = json.loads(subprocess.check_output(decoder, input=bytes(raw), timeout=5))
                if predicate(state):
                    return state
            assert state is not None, (binary, stage, bytes(raw[-1000:]))
            raise AssertionError((binary, stage, state['cursor'], [
                sample for sample, cell in zip(SAMPLES, state['cells'], strict=True)
                if cell['underline']
            ]))

        try:
            await_screen(lambda state: state['cells'][0]['text'] == 'a', 'startup')
            states = []
            for keys, cursor, underlined in STEPS:
                os.write(master, keys)
                state = await_screen(lambda state: (
                    state['cursor'] == list(cursor)
                    and [sample for sample, cell in zip(SAMPLES, state['cells'], strict=True)
                         if cell['underline']] == sorted(underlined)
                ), keys)
                states.append({'keys': keys.decode(), 'cursor': state['cursor'], 'cells': state['cells']})
            for _ in range(2):
                os.write(master, b':q!\r')
                receive()
            assert child.wait(timeout=10) == 0
            assert termios.tcgetattr(slave) == original
            assert source.read_bytes() == SOURCE
            return states
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)


native = observe(VIM, True)
rust = observe(ROOT / 'target/debug/rust-vim', False)
output = Path(os.environ.get('RV_CURSORLINE_OBSERVATIONS', ROOT / 'target/pty-cursorline.json'))
output.write_text(json.dumps({'native': native, 'rust': rust}, indent=2))
for expected, actual in zip(native, rust, strict=True):
    assert actual == expected, (actual['keys'], [
        (sample, a, b) for sample, a, b in zip(SAMPLES, actual['cells'], expected['cells'], strict=True)
        if a != b
    ])
print(f'cursorline: {len(STEPS)} terminal states matched')
