#!/usr/bin/env python3
"""置換式の診断、Enter待ち、次の編集を実端末で比較する。"""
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
RUST = Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve()
SCREEN = Path(os.environ.get('RV_COMMAND_SCREEN',
                             ROOT / 'target/debug/examples/command-screen')).resolve()
OUTPUT = Path(os.environ.get('RV_SUBSTITUTE_PATTERN_ERRORS',
                             ROOT / 'target/substitute-pattern-errors-pty.json'))
VIM = shutil.which('vim')
assert subprocess.check_output([VIM, '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
SOURCE = b'a b a b\nnext\n'
SAVED = b'Y b a b\nnext\n'
E33 = 'E33: No previous substitute regular expression'
E35 = 'E35: No previous regular expression'
E54 = r'E54: Unmatched \('
E476 = 'E476: Invalid command'
ACK = 'Press ENTER or type command to continue'
CASES = [
    (r's//Y/ | s/a/Z/', [E35, E476]),
    (r's\&Y&', [E33, E476]),
    (r's/\(/Y/', [E54, E476]),
    (r's/a/X/n | s\/Y/', ['1 match on 1 line', E35, E476]),
    (r's//Y/e', [E35]),
    (r's\&Y&e', [E33]),
    (r's/\(/Y/e', [E54]),
    ('s', [E33]),
    ('s/Z/Y/', ['E486: Pattern not found: Z']),
    (r's\xYx | s/a/Z/', [r'E10: \ should be followed by /, ? or &']),
]


def session(binary, is_vim, command, messages):
    with tempfile.TemporaryDirectory(prefix='rv-substitute-pattern-errors-') as directory:
        path = Path(directory) / 'buffer'
        path.write_bytes(SOURCE)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        flags = ['-N', '-n'] if is_vim else []
        process = subprocess.Popen([binary, '-u', 'NONE', '-i', 'NONE', *flags, path],
                                   stdin=slave, stdout=slave, stderr=slave,
                                   env=os.environ | {'TERM': 'xterm-256color'})
        raw = bytearray()

        def receive():
            if select.select([master], [], [], .02)[0]:
                try:
                    raw.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO:
                        raise

        def grid():
            frame = json.loads(subprocess.check_output([SCREEN, '--full'], input=raw))
            return [''.join(row).rstrip() for row in frame['grid']]

        def wait(predicate):
            end = time.monotonic() + 8
            while not predicate():
                if process.poll() is not None:
                    assert predicate(), (binary, command, grid()[-5:])
                    return
                assert time.monotonic() < end, (binary, command, grid()[-5:])
                receive()

        try:
            wait(lambda: grid()[0].startswith('a b a b'))
            os.write(master, (':' + command + '\r').encode())
            expected = messages + ([ACK] if len(messages) > 1 else [])
            wait(lambda: grid()[-len(expected):] == expected)
            observed = grid()[-len(expected):]
            assert path.read_bytes() == SOURCE
            if len(messages) > 1:
                os.write(master, b'\r')
                wait(lambda: grid()[0].startswith('a b a b') and grid()[-1] != ACK)
            os.write(master, b':s/a/Y/\r')
            wait(lambda: grid()[0].startswith('Y b a b'))
            os.write(master, b':wq\r')
            end = time.monotonic() + 8
            while process.poll() is None:
                assert time.monotonic() < end
                receive()
            result = {'footer': observed, 'saved': list(path.read_bytes()),
                      'restored': termios.tcgetattr(slave) == before, 'exit': process.wait()}
            assert result['restored'] and result['exit'] == 0
            assert path.read_bytes() == SAVED
            return result
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


observations = []
for command, messages in CASES:
    native = session(VIM, True, command, messages)
    rust = session(RUST, False, command, messages)
    observations.append({'command': command, 'native': native, 'rust': rust})
    assert native == rust, command
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps(observations, indent=2))
print(f'Substitute pattern errors: {len(observations)} PTY pairs matched')
