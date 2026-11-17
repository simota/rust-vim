#!/usr/bin/env python3
"""Mainのfileformats選択と追加入力・実保存・端末復元をVimへ照合する。"""
from pathlib import Path
import errno
import fcntl
import hashlib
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
VIM = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
MAIN = ROOT / 'target/debug/rust-vim'
SCREEN = ROOT / 'target/debug/examples/command-screen'
OUTPUT = Path(os.environ.get('RV_FILE_FORMAT_LIST_PTY_OBSERVATIONS', ROOT / 'target/file-format-list-pty.json'))
CASES = [
    ('mac,unix', 'unix', b'A\rB\r', 'mac', False, b'A\rBX\r'),
    ('unix', 'unix', b'A\r\nB\r\n', 'unix', False, b'A\r\nB\rX\n'),
    ('dos', 'unix', b'A\nB\n', 'dos', False, b'A\r\nBX\r\n'),
    ('mac,unix', 'unix', b'AB', 'mac', False, b'ABX'),
    ('dos,unix', 'unix', b'AB', 'dos', False, b'ABX'),
    ('', 'dos', b'A\nB\n', 'dos', False, b'A\r\nBX\r\n'),
    ('mac,unix', 'unix', b'AB', 'mac', True, b'ABX\r'),
    ('dos,unix', 'unix', b'AB', 'dos', True, b'ABX\r\n'),
]


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


before = {str(path): fingerprint(path) for path in [VIM, MAIN, SCREEN, Path(__file__)]}
rows = []
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix='rv-file-option-settings-pty-') as directory:
        work = Path(directory)
        for index, (formats, global_format, source, expected_format, force_eol, expected) in enumerate(CASES):
            row = {'ffs': formats, 'global_ff': global_format, 'input': list(source), 'expected_ff': expected_format, 'force_eol': force_eol, 'expected': list(expected)}
            rows.append(row)
            for side in ['native', 'rust']:
                case = work / f'{index}-{side}'
                case.mkdir()
                body = case / 'body'
                body.write_bytes(source)
                (case / 'base').write_bytes(b'base\n')
                master, slave = pty.openpty()
                fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
                initial_terminal = termios.tcgetattr(slave)
                raw = bytearray()
                args = [str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if side == 'native' else [str(MAIN), '-u', 'NONE']
                if side == 'native':
                    args += ['-c', 'set nofixeol']
                environment = {**os.environ, 'LC_ALL': 'C.UTF-8', 'LANGUAGE': 'C', 'TERM': 'xterm-256color'}
                process = subprocess.Popen(args + ['base'], cwd=case, env=environment, stdin=slave, stdout=slave, stderr=slave)

                def pump(duration=.02):
                    if select.select([master], [], [], duration)[0]:
                        try:
                            raw.extend(os.read(master, 65536))
                        except OSError as error:
                            if error.errno != errno.EIO:
                                raise

                def wait(predicate):
                    deadline = time.monotonic() + 10
                    while not predicate():
                        if process.poll() is not None:
                            assert predicate(), bytes(raw[-1500:])
                            return
                        assert time.monotonic() < deadline, bytes(raw[-1500:])
                        pump(.02)

                try:
                    wait(lambda: b'base' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw))
                    def view():
                        screen = json.loads(subprocess.check_output([str(SCREEN), '--full'], input=bytes(raw), timeout=5))
                        return '\n'.join(''.join(line).rstrip() for line in screen['grid'])

                    eol_command = ':set eol\r' if force_eol else ''
                    os.write(master, f':setglobal ff={global_format}\r:set ffs={formats}\r:edit! body\r{eol_command}:set ff?\r'.encode())
                    wait(lambda: 'fileformat=' + expected_format in view())
                    row[side + '_format_screen'] = view()
                    assert body.read_bytes() == source, row
                    os.write(master, b'GAX\x1b:wq\r')
                    wait(lambda: process.poll() is not None)
                    while select.select([master], [], [], 0)[0]:
                        size = len(raw)
                        pump()
                        if len(raw) == size:
                            break
                    observed = {'exit': process.wait(), 'saved': list(body.read_bytes()), 'restored': termios.tcgetattr(slave) == initial_terminal, 'raw': list(raw)}
                    row[side] = observed
                    assert observed['exit'] == 0 and observed['restored'] and observed['saved'] == list(expected), row
                finally:
                    if process.poll() is None:
                        process.kill()
                        process.wait()
                    os.close(master)
                    os.close(slave)
            assert row['native']['saved'] == row['rust']['saved'], row
finally:
    errors = [name for name, value in before.items() if fingerprint(Path(name)) != value]
    OUTPUT.write_text(json.dumps({'cases': len(rows), 'expected_cases': len(CASES), 'observations': rows, 'integrity_errors': errors}, ensure_ascii=False, indent=2))
    assert not errors, errors
print('Main file format lists', len(rows), 'matched', flush=True)
