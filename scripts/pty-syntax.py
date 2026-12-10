#!/usr/bin/env python3
"""構文解析ワーカーから端末への色の反映を確かめる。"""
import fcntl
import json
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

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve()
SCREEN = ROOT / 'target/debug/examples/command-screen'
SOURCE = b'fn example() {}\n' * 45 + b'const END: u8 = 5;\n'


def session(name, body, steps):
    with tempfile.TemporaryDirectory(prefix='rv-syntax-') as directory:
        root = Path(directory)
        source = root / name
        source.write_bytes(body)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        original = termios.tcgetattr(slave)
        env = {**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'TMPDIR': directory}
        env.pop('NO_COLOR', None)
        child = subprocess.Popen(
            [BINARY, '-u', 'NONE', source.name], cwd=root, env=env,
            stdin=slave, stdout=slave, stderr=slave,
        )
        output = bytearray()
        decoder = [SCREEN, '--full', *(f'--cell={row},0' for row in range(23))]

        def receive():
            if select.select([master], [], [], .05)[0]:
                output.extend(os.read(master, 65536))

        def screen():
            return json.loads(subprocess.check_output(decoder, input=bytes(output), timeout=5))

        def until(predicate):
            deadline = time.monotonic() + 10
            frame = None
            while time.monotonic() < deadline and child.poll() is None:
                receive()
                frame = screen()
                if predicate(frame):
                    return
            raise AssertionError((name, frame, bytes(output[-512:])))

        def first(text, color):
            return lambda frame: (
                ''.join(frame['grid'][0]).startswith(text) and frame['cells'][0]['fg'] == color
            )

        try:
            steps(master, until, first, receive, screen)
            os.write(master, b':q!\r')
            assert wait_for_exit(child, master, output, timeout=10) == 0
            assert termios.tcgetattr(slave) == original
            assert source.read_bytes() == body
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)


def check(extension, enabled):
    def steps(master, until, first, receive, screen):
        until(first('fn example()', 'Idx(3)' if enabled else 'Default'))
        if enabled:
            os.write(master, b'I// \x1b')
            until(first('// fn example()', 'Idx(8)'))
            os.write(master, b'u')
            until(first('fn example()', 'Idx(3)'))
            os.write(master, b'G')
            until(lambda frame: any(
                ''.join(row).startswith('const END:') and cell['fg'] == 'Idx(3)'
                for row, cell in zip(frame['grid'], frame['cells'])
            ))
        else:
            os.write(master, b'G')
            until(lambda frame: any(''.join(row).startswith('const END:') for row in frame['grid']))
            end = time.monotonic() + .2
            while time.monotonic() < end:
                receive()
            assert all(cell['fg'] == 'Default' for cell in screen()['cells'])

    session(f'source.{extension}', SOURCE, steps)


def check_highlight_command():
    def steps(master, until, first, receive, screen):
        until(first('fn example()', 'Idx(3)'))
        os.write(master, b':hi Keyword ctermfg=1\r')
        until(first('fn example()', 'Idx(1)'))
        os.write(master, b':hi link Keyword Comment\r')
        until(first('fn example()', 'Idx(1)'))
        os.write(master, b':hi! link Keyword Comment\r')
        until(first('fn example()', 'Idx(8)'))
        os.write(master, b':hi clear\r')
        until(first('fn example()', 'Idx(3)'))

    session('source.rs', SOURCE, steps)


def check_detection():
    def echo(color):
        return lambda frame: (
            ''.join(frame['grid'][1]).startswith('echo hi') and frame['cells'][1]['fg'] == color
        )

    def shebang(master, until, first, receive, screen):
        until(echo('Idx(14)'))
        os.write(master, b':set ft=text\r')
        until(echo('Default'))
        os.write(master, b':setlocal filetype=\r')
        until(echo('Idx(14)'))

    def undetected(master, until, first, receive, screen):
        until(echo('Default'))
        end = time.monotonic() + .2
        while time.monotonic() < end:
            receive()
        assert all(cell['fg'] == 'Default' for cell in screen()['cells'][:2])
        os.write(master, b':set ft=sh\r')
        until(echo('Idx(14)'))

    session('script', b'#!/bin/sh\necho hi\n', shebang)
    session('notes', b'# no shebang\necho hi\n', undetected)


check('rs', os.environ.get('RV_SYNTAX_DISABLED') != '1')
check('unsupported', False)
print('Rust syntax: startup, edit, undo, scroll; unsupported grammar remains plain')
check_highlight_command()
print(':highlight recolors, links and clears the drawn syntax')
check_detection()
print("Shell syntax: a #! line or 'filetype' chooses the grammar")
