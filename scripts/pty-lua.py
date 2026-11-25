#!/usr/bin/env python3
"""Luaフックを実端末で実行し、編集、undo、ドット反復、保存を検証する。"""
import fcntl
import json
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
BINARY = Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve()
SCREEN = ROOT / 'target/debug/examples/command-screen'
ANSI = re.compile(rb'\x1b\[[0-?]*[ -/]*[@-~]')
HOOKS = '''
local saw_insert = false
return {
    BufRead = function(ctx)
        assert(ctx.read(0, 5) == 'alpha')
        assert(ctx.path:match('source$'))
        return {{start=0, finish=0, text='R'}}
    end,
    ModeChanged = function(ctx)
        if ctx.mode == 'insert' then saw_insert = true end
    end,
    TextChanged = function(ctx)
        if saw_insert and ctx.read(ctx.bytes - 1, ctx.bytes) == 'X' then
            return {{start=ctx.bytes, finish=ctx.bytes, text='T'}}
        end
    end,
    BufWrite = function(ctx)
        return {{start=ctx.bytes, finish=ctx.bytes, text='W'}}
    end,
}
'''
LOOP = 'return { TextChanged = function() while true do end end }'


def check(plugin, script):
    with tempfile.TemporaryDirectory(prefix='rv-lua-') as directory:
        root = Path(directory)
        source = root / 'source'
        source.write_bytes(b'alpha\n')
        config = root / 'init.lua'
        config.write_text(plugin)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        original = termios.tcgetattr(slave)
        child = subprocess.Popen(
            [BINARY, '-u', 'NONE', source.name], cwd=root, stdin=slave, stdout=slave, stderr=slave,
            env={**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'TMPDIR': directory,
                 'RUST_VIM_LUA': str(config), 'LC_ALL': 'C.UTF-8'},
        )
        output = bytearray()

        def await_screen(expected=None, diagnostic=None):
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and child.poll() is None:
                if select.select([master], [], [], .05)[0]:
                    output.extend(os.read(master, 65536))
                if diagnostic and diagnostic.encode() not in ANSI.sub(b'', output):
                    continue
                if expected is None:
                    return
                state = json.loads(subprocess.check_output([SCREEN, '--full'], input=bytes(output), timeout=5))
                if ''.join(state['grid'][0]).rstrip() == expected:
                    return
            raise AssertionError((expected, diagnostic, ANSI.sub(b'', output)[-1500:]))

        def send(keys):
            os.write(master, keys)

        try:
            saved = script(await_screen, send)
            assert wait_for_exit(child, master, output, timeout=10) == 0
            assert source.read_bytes() == saved
            assert termios.tcgetattr(slave) == original
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)


def edit_undo_repeat(await_screen, send):
    await_screen('Ralpha')
    send(b'AX\x1b')
    await_screen('RalphaXT')
    send(b'u')
    await_screen('Ralpha')
    send(b'.')
    await_screen('RalphaXT')
    send(b':wq\r')
    return b'RalphaXTW\n'


def interrupts_loop(await_screen, send):
    await_screen('alpha')
    send(b'A!\x1b')
    await_screen('alpha!', '命令数の上限')
    send(b':wq\r')
    return b'alpha!\n'


check(HOOKS, edit_undo_repeat)
print('Lua hooks: file read, mode change, text change, undo, repeat, and write')
check(LOOP, interrupts_loop)
print('Lua instruction limit: editing and saving continue after termination')
