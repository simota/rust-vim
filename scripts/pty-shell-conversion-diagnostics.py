#!/usr/bin/env python3
"""Mainのshell変換診断・確認後の復帰・実入力byteをNativeへ照合する。"""
from pathlib import Path
import errno
import fcntl
import hashlib
import json
import os
import pty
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
OUTPUT = Path(os.environ.get('RV_SHELL_CONVERSION_PTY_OBSERVATIONS', ROOT / 'target/shell-conversion-pty.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
VERSION = subprocess.check_output([str(VIM), '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ') and 'Included patches: 1-3995\n' in VERSION
CASES = [('ascii', 'AあB', 'E513:', None), ('cp932', 'A😀B', 'E513:', None),
         ('unknown', 'AあB', 'E213:', None), ('ucs-2', 'A😀B', None, b'\0A\xf6\0\0B\0\n')]


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


def decode(raw):
    return json.loads(subprocess.check_output([str(SCREEN), '--full'], input=bytes(raw), timeout=5))


def view(raw):
    return '\n'.join(''.join(row).rstrip() for row in decode(raw)['grid'])


fingerprints = {str(path): fingerprint(path) for path in [VIM, MAIN, SCREEN, Path(__file__)]}
rows = []
try:
    with tempfile.TemporaryDirectory(prefix='rv-shell-conversion-pty-') as directory:
        work = Path(directory)
        for index, (encoding, text, error, expected) in enumerate(CASES):
            row = {'encoding': encoding, 'text': text, 'error': error,
                   'expected': list(expected) if expected is not None else None}
            rows.append(row)
            body = (text + '\n').encode()
            for side in ['native', 'rust']:
                case = work / f'{index}-{side}'
                case.mkdir()
                (case / 'base').write_bytes(body)
                source = fingerprint(case / 'base')
                master, slave = pty.openpty()
                fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
                before = termios.tcgetattr(slave)
                raw = bytearray()
                row[side] = {}
                args = [str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if side == 'native' else [str(MAIN), '-u', 'NONE']
                environment = {**os.environ, 'LC_ALL': 'C.UTF-8', 'LANGUAGE': 'C', 'SHELL': '/bin/sh', 'TERM': 'xterm-256color'}
                process = subprocess.Popen(args + ['base'], cwd=case, env=environment,
                                           stdin=slave, stdout=slave, stderr=slave)

                def pump(duration=.02):
                    if select.select([master], [], [], duration)[0]:
                        try:
                            chunk = os.read(master, 65536)
                        except OSError as exc:
                            if exc.errno != errno.EIO:
                                raise
                            return False
                        raw.extend(chunk)
                        return bool(chunk)
                    return False

                def wait(predicate):
                    deadline = time.monotonic() + 10
                    while not predicate():
                        if process.poll() is not None:
                            assert predicate(), bytes(raw[-1500:])
                            return
                        assert time.monotonic() < deadline, bytes(raw[-1500:])
                        pump(.02)

                try:
                    wait(lambda: view(raw).split('\n')[0].startswith(text))
                    os.write(master, (':set stmp shell=/bin/sh\r:write ++enc=' + encoding + ' !cat > invoked\r').encode())
                    wait(lambda: 'Press ENTER' in view(raw) and
                         (error in view(raw) if error else (case / 'invoked').exists()))
                    pending = view(raw)
                    row[side].update({'pending': pending, 'screen': decode(raw)})
                    if error == 'E513:':
                        assert 'WARNING: Original file may be lost or damaged' in pending, row
                    actual = (case / 'invoked').read_bytes() if (case / 'invoked').exists() else None
                    assert actual == expected, row
                    os.write(master, b'\r')
                    wait(lambda: 'Press ENTER' not in view(raw) and view(raw).split('\n')[0].startswith(text))
                    os.write(master, b':write! ++enc=utf-8 saved\r:q!\r')
                    deadline = time.monotonic() + 10
                    while process.poll() is None:
                        assert time.monotonic() < deadline, (row, view(raw))
                        pump()
                    while pump():
                        pass
                    assert process.returncode == 0, row
                    assert termios.tcgetattr(slave) == before, row
                    assert (case / 'saved').read_bytes() == body, row
                    assert fingerprint(case / 'base') == source, row
                    row[side].update({'exit': process.returncode, 'tty_restored': True,
                                      'saved': list((case / 'saved').read_bytes()),
                                      'child_input': list(actual) if actual is not None else None})
                finally:
                    if process.poll() is None:
                        process.kill()
                        process.wait()
                    row[side].update({'terminal': list(raw), 'final_screen': decode(raw)})
                    os.close(master)
                    os.close(slave)
            row['matched'] = True
            print('Shell conversion PTY:', encoding, 'Native/Main bytes, acknowledgement and TTY matched', flush=True)
finally:
    OUTPUT.write_text(json.dumps({'fingerprints': fingerprints, 'vim_version': VERSION, 'rows': rows}))
    assert all(fingerprint(Path(path)) == expected for path, expected in fingerprints.items())
assert len(rows) == 4 and all(row['matched'] for row in rows)
