#!/usr/bin/env python3
"""外部コマンド中とEnter待ち中の端末リサイズを固定Vimと比較する。"""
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
VIM = shutil.which('vim')
BINARY = os.environ.get('RV_BIN', str(ROOT / 'target/debug/rust-vim'))
SCREEN = ROOT / 'target/debug/examples/command-wrap-screen'
OUTPUT = Path(os.environ.get('RV_SHELL_RESIZE_OBSERVATIONS', ROOT / 'target/shell-resize-pty.json'))
PROMPT = b'Press ENTER or type command to continue'
TEXT = b'abcdef\nnext\nlast\n'
INITIAL_SIZE = (24, 80)
BANNER = 'ALPHA     BRAVO     CHARLIE     DELTA     ECHO     FOXTROT     GOLF'
CASES = [
    ('during-shrink', [(12, 40)], None, b'', 0),
    ('during-grow', [(30, 120)], None, b'', 0),
    ('during-back', [(12, 40), INITIAL_SIZE], None, b'', 0),
    ('after-shrink', [], (12, 40), b'', 0),
    ('after-grow', [], (30, 120), b'', 0),
    ('after-width', [], (24, 40), b'', 0),
    ('after-height', [], (12, 80), b'', 0),
    ('both', [(30, 40)], (12, 80), b'', 0),
    ('empty-clear', [(24, 40)], None, b':set t_cl=\r', 0),
    ('custom-clear', [(24, 40)], None, b':set t_cl=CLEAR-MARK\r', 0),
    ('nonzero-exit', [(24, 40)], None, b'', 7),
    ('control', [], None, b'', 0),
    ('empty-enter', [(12, 40)], None, b':set t_ti=\r', 0),
    ('empty-enter-without-resize', [], None, b':set t_ti=\r', 0),
    ('empty-screen-codes', [(12, 40)], None, b':set t_te= t_ti=\r', 0),
    ('empty-screen-codes-without-resize', [], None, b':set t_te= t_ti=\r', 0),
    ('empty-screen-codes-and-clear', [(12, 40)], None, b':set t_te= t_ti= t_cl=\r', 0),
]


def observe(case, native):
    name, during, after, config, child_exit = case
    with tempfile.TemporaryDirectory(prefix='rv-shell-size-') as directory:
        root = Path(directory)
        body = root / 'body'
        body.write_bytes(TEXT)
        (root / 'child.py').write_text(
            'import os\n'
            'print("Child ready", flush=True)\n'
            'line = input()\n'
            'print("Size:", os.get_terminal_size(), line, flush=True)\n'
            f'print({BANNER!r}, flush=True)\n'
            f'raise SystemExit({child_exit})\n'
        )
        master, slave = pty.openpty()
        geometry = [(0, *INITIAL_SIZE)]
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', *INITIAL_SIZE, 0, 0))
        before = termios.tcgetattr(slave)

        def own_terminal():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        args = [VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else [
            BINARY, '-u', 'NONE', '-i', 'NONE',
        ]
        process = subprocess.Popen(
            args + [body.name], stdin=slave, stdout=slave, stderr=slave,
            preexec_fn=own_terminal, cwd=root,
            env={**os.environ, 'TERM': 'xterm-256color', 'SHELL': '/bin/sh'},
        )
        raw = bytearray()

        def screen():
            result = json.loads(subprocess.check_output(
                [SCREEN], input=json.dumps([list(raw), geometry]).encode(), timeout=10,
            ))
            return {'cursor': result['cursor'], 'rows': [''.join(row).rstrip() for row in result['grid']]}

        def pump(seconds=.22):
            deadline = time.monotonic() + seconds
            while time.monotonic() < deadline:
                wait_time = min(.015, max(0, deadline - time.monotonic()))
                if select.select([master], [], [], wait_time)[0]:
                    raw.extend(os.read(master, 65536))

        def wait(predicate):
            deadline = time.monotonic() + 10
            while not predicate():
                if process.poll() is not None:
                    assert predicate(), (name, native, process.returncode, bytes(raw[-1400:]))
                    return
                assert time.monotonic() < deadline, (name, native, bytes(raw[-1400:]))
                pump(.02)

        def resize(size):
            pump(.05)
            geometry.append((len(raw), *size))
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', *size, 0, 0))
            pump()

        try:
            wait(lambda: screen()['rows'][0] == 'abcdef')
            os.write(master, config + b':!/usr/bin/python3 child.py\r')
            wait(lambda: b'Child ready' in raw)
            for size in during:
                resize(size)
            os.write(master, b'payload\r')
            wait(lambda: PROMPT in raw)
            pump()
            first = screen()
            rows, cols = during[-1] if during else INITIAL_SIZE
            assert f'columns={cols}, lines={rows}) payload'.encode() in raw
            if child_exit:
                assert f'shell returned {child_exit}'.encode() in raw
            if after:
                resize(after)
            second = screen()
            os.write(master, b'\r')
            wait(lambda: screen()['rows'][0].startswith('abcdef'))
            pump()
            resumed = screen()
            os.write(master, b'x:wq\r')
            wait(lambda: process.poll() is not None)
            return {
                'first': first, 'second': second, 'resumed': resumed,
                'saved': list(body.read_bytes()), 'exit': process.returncode,
                'restored': termios.tcgetattr(slave) == before,
                'wire': raw.hex(), 'geometry': geometry,
            }
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


OUTPUT.parent.mkdir(parents=True, exist_ok=True)
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('shell-resize-native.json').read_text(encoding='utf-8'))
records = []
for case in CASES:
    native = observe(case, True)
    rust = observe(case, False)
    expected = list(b'bcdef\nnext\nlast\n')
    for result in (native, rust):
        assert result['saved'] == expected and result['exit'] == 0 and result['restored']
    differences = [key for key in ('first', 'second', 'resumed', 'saved', 'exit', 'restored')
                   if native[key] != rust[key]]
    records.append({'name': case[0], 'native': native, 'rust': rust, 'differences': differences})
    OUTPUT.write_text(json.dumps(records))
    print(case[0], differences, flush=True)
    expected_state = fixed.pop(case[0])
    for editor, state in zip(('native', 'rust'), (native, rust), strict=True):
        snapshot = {field: state[field] for field in ('first', 'second', 'resumed', 'saved', 'exit', 'restored')}
        assert snapshot == expected_state, ('fixed shell-resize', case[0], editor, expected_state, snapshot)
assert not any(row['differences'] for row in records)
assert not fixed, ('unused fixed terminal observations', list(fixed))
