#!/usr/bin/env python3
"""固定Vimと自動保存後の操作、実保存バイト、端末復元を比較する。"""
import errno
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
NATIVE = shutil.which('vim')
assert subprocess.check_output([NATIVE, '--version']).startswith(b'VIM - Vi IMproved 8.2 ')
BINARY = str(Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve())
SCREEN = str(Path(os.environ.get('RV_COMMAND_SCREEN',
                                 ROOT / 'target/debug/examples/command-screen')).resolve())
OUTPUT = Path(os.environ.get('RV_AUTOWRITE_PTY', ROOT / 'target/autowrite-pty.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)

original = b'abc\n'
modified = b'Xabc\n'
target = b'next\ntarget\n'
cases = [
    ('aw-quit', b'aw', b':q\r', 'refused-quit', original, None),
    ('awa-quit', b'awa', b':q\r', 'quit', modified, None),
    ('awa-force-quit', b'awa', b':q!\r', 'quit', original, None),
    ('awa-quit-new', b'awa', b':q\r', 'new-quit', b'X\n', None),
    ('awa-edit', b'awa', b':edit next.txt\r', 'edit', modified, target),
    ('awa-edit-force', b'awa', b':edit! next.txt\r', 'edit', original, target),
    ('awa-edit-plus', b'awa', b':edit +2 next.txt\r', 'edit-plus', modified, b'next\ntarget!\n'),
    ('awa-enew', b'awa', b':enew\r', 'enew', modified, b''),
    ('awa-readonly-edit', b'awa ro', b':edit next.txt\r', 'refused-edit', original, modified),
    ('aw-shell', b'aw', b':!cat source.txt\r', 'shell', modified, None),
    ('awa-shell', b'awa', b':!cat source.txt\r', 'shell', modified, None),
    ('plain-shell', b'noaw noawa', b':!cat source.txt\r', 'shell', original, None),
    ('nowarn-shell', b'nowarn', b':!cat source.txt\r', 'shell', original, None),
    ('warn-unmodified-shell', b'warn', b':!cat source.txt\r', 'shell', original, None),
    ('aw-readonly-shell', b'aw ro', b':!cat source.txt\r', 'shell', original, None),
    ('awa-filter', b'awa', b':1!cat\r', 'filter', original, modified),
    ('aw-read-shell', b'aw', b':read !cat source.txt\r', 'filter', original, b'Xabc\nabc\n'),
    ('awa-write-shell', b'awa', b':write !tee shell-input\r', 'write-shell', original, None),
    ('awa-save-failed-edit', b'awa', b':edit next.txt\r', 'failed-edit', None, b'X\n'),
    ('aw-save-failed-shell', b'aw', b':!echo shell-ran\r', 'failed-shell', None, None),
    ('aw-nowarn-save-failed-shell', b'aw nowarn', b':!echo shell-ran\r', 'failed-shell', None, None),
]

def run(case, native):
    name, options, command, mode, expected_file, expected_buffer = case
    failed_save = mode in ('failed-edit', 'failed-shell')
    with tempfile.TemporaryDirectory(prefix='rv-autowrite-pty-') as temporary:
        root = Path(temporary)
        source_name = 'missing/source.txt' if failed_save else 'source.txt'
        source, saved = root / source_name, root / 'saved'
        if not failed_save and mode != 'new-quit':
            source.write_bytes(original)
        (root / 'next.txt').write_bytes(target)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        def own_terminal():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)
        args = [NATIVE, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else [BINARY, '-u', 'NONE']
        process = subprocess.Popen([*args, source_name], cwd=root, stdin=slave, stdout=slave,
                                   stderr=slave, preexec_fn=own_terminal,
                                   env={**os.environ, 'TERM': 'xterm-256color', 'SHELL': '/bin/sh'})
        raw = bytearray()
        def receive():
            if select.select([master], [], [], .02)[0]:
                try:
                    raw.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO or process.poll() is None:
                        raise
        def plain(offset=0):
            return re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw[offset:]).replace(b'\r', b'')
        def wait(predicate):
            deadline = time.monotonic() + 10
            while not predicate():
                assert time.monotonic() < deadline, (name, native, bytes(raw[-1500:]))
                if process.poll() is not None:
                    assert predicate(), (name, native, bytes(raw[-1500:]))
                    return
                receive()
        def settle(seconds):
            deadline = time.monotonic() + seconds
            while process.poll() is None and time.monotonic() < deadline:
                receive()
        def send(keys):
            os.write(master, keys)
        def screen_rows():
            screen = json.loads(subprocess.check_output([SCREEN, '--full'],
                                                        input=bytes(raw), timeout=10))
            return [''.join(row).rstrip() for row in screen['grid']]
        try:
            opened = (b'[New DIRECTORY]' if failed_save else
                      b'[New]' if mode == 'new-quit' else original.rstrip())
            wait(lambda: not termios.tcgetattr(slave)[3] & termios.ICANON and
                 opened in plain())
            if name != 'warn-unmodified-shell':
                send(b'iX\x1b')
                settle(1.2)
            send(b':set ' + options + b'\r')
            settle(.2)
            offset = len(raw)
            send(command)
            write_error = b'"missing/source.txt" E212: Can\'t open file for writing'
            if mode in ('shell', 'write-shell', 'failed-shell'):
                wait(lambda: b'Press ENTER or type command to continue' in plain(offset))
                output = plain(offset)
                warning = b'[No write since last change]'
                expected_warning = name in ('plain-shell', 'aw-readonly-shell', 'aw-save-failed-shell')
                assert (warning in output) == expected_warning, (name, native, output)
                if mode == 'failed-shell':
                    echo = output.rfind(b':!echo shell-ran')
                    assert echo >= 0 and write_error in output[:echo], (name, native, output)
                    stdout = output.index(b'\nshell-ran\n', echo)
                    if expected_warning:
                        assert echo < output.index(warning) < stdout, (name, native, output)
                elif mode == 'write-shell':
                    assert (root / 'shell-input').read_bytes() == modified, (name, native)
                else:
                    if expected_warning:
                        assert output.index(warning) < output.index(b'\n' + original), (name, native, output)
                    assert expected_file.rstrip() in plain(offset).splitlines(), (name, native, bytes(raw[offset:]))
                send(b'\r:q!\r')
            elif mode == 'refused-quit':
                settle(.4)
                assert process.poll() is None
                send(b':q!\r')
            elif mode not in ('quit', 'new-quit'):
                if mode in ('edit', 'edit-plus'):
                    wait(lambda: b'target' in plain(offset))
                elif mode == 'refused-edit':
                    def refused():
                        if b'E37:' not in plain(offset):
                            return False
                        return 'E37: No write since last change' in screen_rows()[-1]
                    wait(refused)
                elif mode == 'failed-edit':
                    prompt = 'Press ENTER or type command to continue'
                    wait(lambda: prompt in screen_rows()[-1])
                    lines = screen_rows()
                    error_row = lines.index(write_error.decode())
                    assert lines[error_row + 1:error_row + 3] == [
                        'E37: No write since last change (add ! to override)',
                        prompt,
                    ], (name, native, lines)
                else:
                    settle(.5)
                if mode == 'edit-plus':
                    send(b'A!\x1b')
                    settle(1.2)
                if mode == 'failed-edit' or b'Press ENTER or type command to continue' in plain(offset):
                    send(b'\r')
                if mode in ('failed-edit', 'refused-edit'):
                    send(b':read #\r')
                    wait(lambda: 'target' in screen_rows())
                    send(b'u')
                    wait(lambda: 'target' not in screen_rows())
                send(b':wq! saved\r')
            wait(lambda: process.poll() is not None)
            result = {'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before,
                      'source': list(source.read_bytes()) if source.exists() else None,
                      'saved': list(saved.read_bytes()) if saved.is_file() else None,
                      'target': list((root / 'next.txt').read_bytes())}
            assert result == {'exit': 0, 'restored': True,
                              'source': list(expected_file) if expected_file is not None else None,
                              'saved': list(expected_buffer) if expected_buffer is not None else None,
                              'target': list(target)}, (name, native, result, bytes(raw[-1500:]))
            return result
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)

observations = []
for case in cases:
    row = {'name': case[0]}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = run(case, native)
    observations.append(row)
    OUTPUT.write_text(json.dumps(observations))
    print(row['name'], 'matched', flush=True)
print(f'autowrite: {len(observations)} Native/Main PTY pairs matched', flush=True)
