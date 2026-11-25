#!/usr/bin/env python3
"""フォーカス復帰での外部変更検出と、保持・再読込を固定Vimと比較する。"""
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
SOURCE = b'initial line\n'
CHANGED = b'external text with new length\n'
OTHER = b'other line\n'
CASES = [
    ('clean-keep', b'', 'change', 'W11', b'o', SOURCE),
    ('clean-reload', b'', 'change', 'W11', b'l', CHANGED),
    ('dirty-keep', b'iX\x1b', 'change', 'W12', b'o', b'X' + SOURCE),
    ('deleted', b'', 'remove', 'E211', b'', SOURCE),
    ('created', b'', 'create', 'W13', b'o', b''),
    ('autoread', b':set autoread\r', 'change', '', b'', CHANGED),
    ('inactive-reload', b':split other\r', 'change', 'W11', b'l', OTHER),
]


def observe(binary, options, case):
    name, before, operation, diagnostic, answer, expected = case
    with tempfile.TemporaryDirectory(prefix='rv-focus-file-stat-') as directory:
        root = Path(directory)
        source = root / 'source'
        if operation != 'create':
            source.write_bytes(SOURCE)
        (root / 'other').write_bytes(OTHER)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        original = termios.tcgetattr(slave)
        child = subprocess.Popen(
            [binary, *options, 'source'],
            cwd=root, stdin=slave, stdout=slave, stderr=slave,
            env={**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'LC_ALL': 'C.UTF-8'},
        )
        output = bytearray()

        def await_screen(predicate, stage):
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and child.poll() is None:
                if select.select([master], [], [], .04)[0]:
                    output.extend(os.read(master, 65536))
                state = json.loads(subprocess.check_output([DECODER, '--full'], input=bytes(output), timeout=5))
                rows = [''.join(row).rstrip() for row in state['grid']]
                if predicate(rows):
                    return rows
            raise AssertionError((name, binary, stage, rows[:4], rows[-5:]))

        try:
            await_screen(lambda rows: '[New' in rows[-1] if operation == 'create'
                         else rows[0] == 'initial line', 'startup')
            if before:
                os.write(master, before)
                wanted = {
                    'dirty-keep': 'Xinitial line',
                    'autoread': ':set autoread',
                    'inactive-reload': 'other line',
                }[name]
                await_screen(lambda rows: any(wanted in row for row in rows), 'prepare')
            if operation == 'remove':
                source.unlink()
            else:
                source.write_bytes(CHANGED)
                now = time.time() + 5
                os.utime(source, (now, now))
            os.write(master, b'\x1b[O\x1b[I')
            warning = None
            if diagnostic:
                rows = await_screen(lambda rows: (
                    any(row.startswith(diagnostic + ':') for row in rows)
                    and (not answer or '[O]K, (L)oad File:' in rows[-1])
                ), 'focus')
                warning = next(row for row in rows if row.startswith(diagnostic + ':'))
            else:
                await_screen(lambda rows: rows[0] == CHANGED.decode().rstrip(), 'autoread')
            if answer:
                os.write(master, answer)
                await_screen(lambda rows: '[O]K, (L)oad File:' not in rows[-1], 'dismiss')
                if answer == b'l':
                    await_screen(lambda rows: any(row == CHANGED.decode().rstrip() for row in rows),
                                 'reload')
            os.write(master, b':write observed\r')
            await_screen(lambda _: (root / 'observed').is_file(), 'copy')
            if name == 'inactive-reload':
                os.write(master, b'\x17w:write observed-source\r')
                await_screen(lambda _: (root / 'observed-source').is_file(), 'copy reloaded buffer')
                os.write(master, b':q!\r')
                await_screen(lambda rows: not any(row == 'other line' for row in rows)
                             or not any(row == CHANGED.decode().rstrip() for row in rows), 'close split')
            os.write(master, b':q!\r')
            try:
                status = wait_for_exit(child, master, output, timeout=10)
            except subprocess.TimeoutExpired:
                latest = json.loads(subprocess.check_output(
                    [DECODER, '--full'], input=bytes(output), timeout=5,
                ))
                raise AssertionError((name, binary, [''.join(row).rstrip() for row in latest['grid']],
                                      bytes(output[-600:]))) from None
            assert status == 0
            assert termios.tcgetattr(slave) == original
            assert (root / 'observed').read_bytes() == expected
            if name == 'inactive-reload':
                assert (root / 'observed-source').read_bytes() == CHANGED
            if operation == 'remove':
                assert not source.exists()
            else:
                assert source.read_bytes() == CHANGED
            return warning
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)


for case in CASES:
    native = observe(VIM, ['-Nu', 'NONE', '-N', '-n', '-i', 'NONE'], case)
    rust = observe(ROOT / 'target/debug/rust-vim', ['-u', 'NONE'], case)
    if native:
        assert rust.startswith(native.rstrip()), (case[0], native, rust)
    print(f'focus file stat: {case[0]} matched', flush=True)
