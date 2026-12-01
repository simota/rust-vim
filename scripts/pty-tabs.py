#!/usr/bin/env python3
"""実端末でタブを開き、編集・保存・終了までVim 8.2と比較する。"""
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
OUTPUT = Path(os.environ.get('RV_TAB_OBSERVATIONS', ROOT / 'target/pty-tabs.json'))
CASES = (
    ('split other | wincmd T', ' source  other ', True),
    ('vsplit other | 1wincmd T | tabnext # | tabnext #', ' other  source ', True),
    ('tabnew other', ' source  other ', True),
    ('$tabnew other', ' source  other ', True),
    ('0tabnew other', ' other  source ', True),
    ('tabnew other | tabprevious | tabnext', ' source  other ', True),
    ('tabnew other | tabmove 0 | tablast | tabfirst', ' other  source ', True),
    ('tabnew other | tabmove - | tabnext + | tabnext -', ' other  source ', True),
    ('tabnew other | tabfirst | tabmove # | tabnext #', ' other  source ', True),
    ('tabnew other | tabfirst | normal! gt', ' source  other ', True),
    ('tabnew | tabnew other | 2tabclose', ' source  other ', True),
    ('tabnew other | tabnew | tabonly # | 0tabnew source | tablast', ' source  other ', True),
    ('tabnew', ' source  [No Name] ', False),
)

def observe(command, header, named, native):
    with tempfile.TemporaryDirectory(prefix='rv-tabs-') as directory:
        root = Path(directory)
        source, target = root / 'source', root / 'other'
        source.write_bytes(b'one\ntwo\n')
        target.write_bytes(b'four\nfive\n')
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        original = termios.tcgetattr(slave)
        arguments = ([VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native
                     else [ROOT / 'target/debug/rust-vim', '-u', 'NONE'])
        child = subprocess.Popen([*arguments, 'source'], cwd=root, stdin=slave, stdout=slave, stderr=slave,
                                 env={**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'LC_ALL': 'C.UTF-8'})
        raw = bytearray()

        def receive():
            if select.select([master], [], [], .05)[0]:
                try:
                    raw.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO or child.poll() is None:
                        raise

        def screen():
            state = json.loads(subprocess.check_output([DECODER, '--full'], input=bytes(raw), timeout=5))
            state['lines'] = [''.join(row) for row in state['grid']]
            return state

        def await_screen(predicate):
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and child.poll() is None:
                receive()
                if predicate(screen()):
                    for _ in range(3):
                        receive()
                    return screen()
            raise AssertionError((command, native, screen()['lines'], screen()['cursor']))

        try:
            await_screen(lambda state: state['lines'][0].startswith('one'))
            os.write(master, (':' + command + '\r').encode())
            before = await_screen(lambda state: state['lines'][0].startswith(header)
                                  and state['lines'][0].endswith('X')
                                  and state['lines'][1].startswith('four' if named else ' ')
                                  and state['cursor'] == [0, 1])
            if command.endswith('2tabclose'):
                os.write(master, b':tabs\r')
                def listed(state):
                    lines = [line.rstrip() for line in state['lines']]
                    return any(lines[i:i+4] == ['Tab page 1', '    source',
                                                 'Tab page 2', '>   other']
                               for i in range(len(lines) - 3))
                await_screen(listed)
                os.write(master, b'\r')
                await_screen(lambda state: state['lines'][0].startswith(header)
                             and state['cursor'] == [0, 1])
            if named:
                os.write(master,b'iZ')
                await_screen(lambda state: state['lines'][1].startswith('Zfour'))
                os.write(master,b'\x1b')
                deadline = time.monotonic() + 1.2
                while time.monotonic() < deadline:
                    receive()
                os.write(master,b':wq\r')
            else:
                os.write(master,b':q!\r')
            after = await_screen(lambda state: state['lines'][0].startswith('one'))
            assert child.poll() is None
            assert target.read_bytes() == (b'Zfour\nfive\n' if named else b'four\nfive\n')
            assert source.read_bytes() == b'one\ntwo\n'
            os.write(master,b':q!\r')
            assert child.wait(timeout=10) == 0
            assert termios.tcgetattr(slave) == original
            return dict(before=before['grid'][:23], before_cursor=before['cursor'],
                        after=after['grid'][:23], after_cursor=after['cursor'])
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)

observations = []
for command, header, named in CASES:
    native = observe(command, header, named, True)
    rust = observe(command, header, named, False)
    differences = [key for key in native if native[key] != rust[key]]
    observations.append(dict(command=command, native=native, rust=rust, differences=differences))
    OUTPUT.write_text(json.dumps(observations))
    print(command, differences, flush=True)
assert not any(row['differences'] for row in observations)
