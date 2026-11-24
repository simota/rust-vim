#!/usr/bin/env python3
"""Tab補完した原byteのファイル名でe/r/w/wqを実行し保存byteとTTYを比較する。"""
from pathlib import Path
import fcntl
import json
import os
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
NATIVE = os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')
BINARY = str(Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve())
assert subprocess.check_output([NATIVE, '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
OUTPUT = Path(os.environ.get('RV_RAW_FILENAME_PTY_OBSERVATIONS', 'target/raw-filenames-pty.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
CASES = [
    ('edit-raw', b'e', b'file\xff'), ('read-raw', b'r', b'file\xff'),
    ('write-raw', b'w!', b'file\xff'), ('wq-raw', b'wq!', b'file\xff'),
    ('edit-unicode', b'e', 'fileÿ'.encode()), ('read-overlong', b'r', b'file\xc0\xaf'),
    ('edit-markers', b'e', b'file!#%\xff'), ('read-space', b'r', b'file name\xff'),
]


def run(case, native):
    name, command, filename = case
    with tempfile.TemporaryDirectory(prefix='rv-raw-filename-') as directory:
        base = Path(directory)
        source, saved = base / 'input', base / 'saved'
        target = base / os.fsdecode(filename)
        initial, contents = b'alpha\nnext\nlast\n', b'FILE_MARKER\n'
        source.write_bytes(initial)
        target.write_bytes(contents)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)

        def session():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        args = ([NATIVE, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else
                [BINARY, '-u', 'NONE']) + [str(source)]
        process = subprocess.Popen(args, cwd=base, stdin=slave, stdout=slave, stderr=slave,
                                   preexec_fn=session, env={**os.environ, 'TERM': 'xterm-256color', 'SHELL': '/bin/sh'})
        raw = bytearray()

        def visible():
            return re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw)

        def wait(predicate):
            deadline = time.monotonic() + 10
            while not predicate():
                if process.poll() is not None:
                    assert predicate(), (name, native, process.returncode, bytes(raw[-3000:]))
                    return
                if time.monotonic() > deadline:
                    raise AssertionError((name, native, 'timeout', bytes(raw[-3000:])))
                if select.select([master], [], [], .02)[0]:
                    raw.extend(os.read(master, 65536))

        try:
            wait(lambda: b'alpha' in visible())
            os.write(master, b':' + command + b' file\t\r')
            if command in (b'e', b'r'):
                wait(lambda: b'FILE_MARKER' in visible())
                os.write(master, b':w! saved\r:q!\r')
            elif command == b'w!':
                wait(lambda: target.read_bytes() == initial)
                os.write(master, b':q!\r')
            wait(lambda: process.poll() is not None)
            result = {'exit': process.wait(), 'source': list(source.read_bytes()),
                      'target': list(target.read_bytes()), 'saved': list(saved.read_bytes()) if saved.exists() else None,
                      'restored': termios.tcgetattr(slave) == before}
            expected_saved = contents if command == b'e' else b'alpha\nFILE_MARKER\nnext\nlast\n' if command == b'r' else None
            assert result == {'exit': 0, 'source': list(initial),
                              'target': list(contents if command in (b'e', b'r') else initial),
                              'saved': list(expected_saved) if expected_saved is not None else None, 'restored': True}, result
            return result
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


rows = []
selected = os.environ.get('RV_RAW_FILENAME_CASES')
for case in CASES:
    if selected and case[0] not in selected.split(','):
        continue
    row = {'case': case[0], 'command': list(case[1]), 'filename': list(case[2])}
    rows.append(row)
    for side, native in [('native', True), ('rust', False)]:
        try:
            row[side] = run(case, native)
        except Exception as error:
            row[side] = {'error': str(error)}
        OUTPUT.write_text(json.dumps(rows))
    assert row['native'] == row['rust'] and 'error' not in row['native'], row
    print(case[0], 'physical files/exit/TTY matched', flush=True)
assert len(rows) == 8
