#!/usr/bin/env python3
"""Mainのfileencodings候補による復号と追加入力・実保存・端末復元をVimへ照合する。"""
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
OUTPUT = Path(os.environ.get('RV_FILE_ENCODING_LIST_PTY_OBSERVATIONS', ROOT / 'target/file-encoding-list-pty.json'))
CASES = [
    ('latin1,utf-8', 'café\n'.encode(), 'é', b'caf\xc3\xa9\xe9\n'),
    ('cp932,utf-8', '日本\n'.encode('cp932'), 'あ', '日本あ\n'.encode('cp932')),
    ('ucs-bom,latin1', b'\xff\xfeA\0\n\0', 'é', b'\xff\xfeA\0\xe9\0\n\0'),
    ('utf-8', b'A\xffB\n', '', b'A?B\n'),
    ('ucs-bom,utf-8', b'\xff\xfe', 'é', b'\xff\xfe\xe9\0\n\0'),
]


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


before = {str(path): fingerprint(path) for path in [VIM, MAIN, SCREEN, Path(__file__)]}
rows = []
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix='rv-file-option-settings-pty-') as directory:
        work = Path(directory)
        for index, (encodings, source, appended, expected) in enumerate(CASES):
            row = {'fencs': encodings, 'input': list(source), 'appended': appended, 'expected': list(expected)}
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
                    if appended:
                        os.write(master, f':set fencs={encodings}\r:edit! body\rGA{appended}\x1b:wq\r'.encode())
                    else:
                        def clean(start=0):
                            return re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw[start:])

                        def view():
                            screen = json.loads(subprocess.check_output([str(SCREEN), '--full'], input=bytes(raw), timeout=5))
                            return '\n'.join(''.join(line).rstrip() for line in screen['grid'])

                        diagnostic = 'ILLEGAL BYTE' if side == 'native' else '上書きには :w! が必要です'
                        os.write(master, f':set fencs={encodings}\r:edit! body\r'.encode())
                        wait(lambda: diagnostic in view())
                        row[side + '_read_screen'] = view()
                        os.write(master, b':set fenc?\r')
                        wait(lambda: 'fileencoding=' in view())
                        row[side + '_encoding_screen'] = view()
                        start = len(raw)
                        os.write(master, b':wq\r')
                        refused = b'E45:' if side == 'native' else '文字コード'.encode()
                        message = 'E45:' if side == 'native' else '上書きには :w! が必要です'
                        wait(lambda: refused in clean(start) and message in view())
                        row[side + '_refused_screen'] = view()
                        assert process.poll() is None and body.read_bytes() == source, row
                        row[side + '_normal_save_refused'] = True
                        os.write(master, b':wq!\r')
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
print('Main file encoding lists', len(rows), 'matched', flush=True)
