#!/usr/bin/env python3
"""原byte付き+commandをNative実端末とdriverの実保存/診断/継続へ照合する。"""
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
DRIVER = ROOT / 'target/debug/examples/ex-driver'
MAIN = ROOT / 'target/debug/rust-vim'
SCREEN = ROOT / 'target/debug/examples/command-screen'
FIXTURE = ROOT / 'crates/rv-ex/tests/fixtures/native_raw_plus.tsv'
OUTPUT = Path(os.environ.get('RV_RAW_PLUS_OBSERVATIONS', ROOT / 'target/raw-edit-plus.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
VERSION = subprocess.check_output([str(VIM), '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ') and 'Included patches: 1-3995\n' in VERSION


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


def run_main(case, command):
    case.mkdir()
    start = next(index for index, byte in enumerate(command) if byte >= 128)
    end = start
    while end < len(command) and command[end] >= 128:
        end += 1
    unit = command[start:end]
    initial = os.fsdecode(unit)
    original = {initial: b'base\n', 'target': b'foo\nnext\nlast\n'}
    for name, body in original.items():
        (case / name).write_bytes(body)
    before = {name: fingerprint(case / name) for name in original}
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
    terminal_before = termios.tcgetattr(slave)
    raw = bytearray()
    process = subprocess.Popen([str(MAIN), '-u', 'NONE', initial], cwd=case,
        stdin=slave, stdout=slave, stderr=slave,
        env={**os.environ, 'TERM': 'xterm-256color', 'SHELL': '/bin/sh'})

    def pump():
        if select.select([master], [], [], .02)[0]:
            try:
                raw.extend(os.read(master, 65536))
            except OSError as exc:
                if exc.errno != errno.EIO:
                    raise

    try:
        deadline = time.monotonic() + 15
        while True:
            assert process.poll() is None and time.monotonic() < deadline
            pump()
            screen = json.loads(subprocess.check_output([str(SCREEN), '--full'], input=bytes(raw), timeout=5))
            if ''.join(screen['grid'][0]).startswith('base'):
                break
        keys = b':' + command[:start] + b'\x12%' + command[end:] + b'\r'
        os.write(master, keys)
        while True:
            assert process.poll() is None and time.monotonic() < deadline
            pump()
            screen = json.loads(subprocess.check_output([str(SCREEN), '--full'], input=bytes(raw), timeout=5))
            if ''.join(screen['grid'][0]).strip() and not ''.join(screen['grid'][0]).startswith('base'):
                break
        settle = min(deadline, time.monotonic() + .12)
        while time.monotonic() < settle:
            pump()
        post = json.loads(subprocess.check_output([str(SCREEN), '--full'], input=bytes(raw), timeout=5))
        acknowledgement = any('Press ENTER' in ''.join(row) for row in post['grid'])
        if acknowledgement:
            os.write(master, b'\r')
        os.write(master, b':write! saved\r:q!\r')
        while process.poll() is None:
            assert time.monotonic() < deadline
            pump()
        assert process.returncode == 0 and termios.tcgetattr(slave) == terminal_before
        assert all(fingerprint(case / name) == before[name] for name in original)
        return {'saved': list((case / 'saved').read_bytes()), 'exit': process.returncode,
                'terminal': list(raw), 'tty_restored': True, 'post': post, 'acknowledged': acknowledgement}
    except BaseException:
        state = {'terminal': list(raw), 'files': {f.name: list(f.read_bytes()) for f in case.iterdir() if f.is_file()}}
        state['screen'] = json.loads(subprocess.check_output([str(SCREEN), '--full'], input=bytes(raw), timeout=5))
        OUTPUT.with_suffix('.main-failure.json').write_text(json.dumps(state))
        raise
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        os.close(master)
        os.close(slave)


fingerprints = {str(f): fingerprint(f) for f in [VIM, DRIVER, MAIN, SCREEN, FIXTURE, Path(__file__)]}
cases = [tuple(bytes.fromhex(part) if part != '-' else b'' for part in line.split('\t'))
         for line in FIXTURE.read_text().splitlines() if not line.startswith('#')]
assert len(cases) == 6
rows = []
try:
    with tempfile.TemporaryDirectory(prefix='rv-raw-plus-') as directory:
        work = Path(directory)
        for index, (plus, saved, error) in enumerate(cases):
            row = {'plus': list(plus), 'expected_saved': list(saved), 'expected_error': list(error)}
            rows.append(row)
            command = b'edit +' + plus + b' target | set report=9'
            for side in ['native', 'rust']:
                case = work / f'{index}-{side}'
                case.mkdir()
                original = {'base': b'base\n', 'target': b'foo\nnext\nlast\n'}
                for name, body in original.items():
                    (case / name).write_bytes(body)
                before = {name: fingerprint(case / name) for name in original}
                if side == 'native':
                    (case / 'command').write_bytes(command + b'\n')
                    master, slave = pty.openpty()
                    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
                    terminal_before = termios.tcgetattr(slave)
                    raw = bytearray()
                    process = subprocess.Popen([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE',
                        '-c', 'set enc=utf-8 nobackup nowritebackup nofsync',
                        '-c', "call writefile(['ready'],'ready')", 'base'], cwd=case,
                        stdin=slave, stdout=slave, stderr=slave,
                        env={**os.environ, 'TERM': 'xterm-256color'})

                    def pump():
                        if select.select([master], [], [], .02)[0]:
                            try:
                                raw.extend(os.read(master, 65536))
                            except OSError as exc:
                                if exc.errno != errno.EIO:
                                    raise

                    try:
                        deadline = time.monotonic() + 10
                        while not (case / 'ready').exists():
                            assert process.poll() is None and time.monotonic() < deadline
                            pump()
                        keys = (b":let v:errmsg=''\r:silent! source command\r"
                                b":call writefile([v:errmsg],'error','b')\r"
                                b":call writefile([expand('%')],'name','b')\r"
                                b":call writefile([printf('%d,%d,%d',line('.'),col('.'),&report)],'state','b')\r"
                                b":write! saved\r:qa!\r")
                        os.write(master, keys)
                        while process.poll() is None:
                            assert time.monotonic() < deadline
                            pump()
                        assert process.returncode == 0 and termios.tcgetattr(slave) == terminal_before
                        position = list(map(int, (case / 'state').read_text().split(',')))
                        row[side] = {'saved': list((case / 'saved').read_bytes()),
                                     'error': list((case / 'error').read_bytes()),
                                     'name': list((case / 'name').read_bytes()),
                                     'cursor': position[:2], 'report': position[2],
                                     'exit': process.returncode, 'terminal': list(raw), 'tty_restored': True}
                    finally:
                        if process.poll() is None:
                            process.kill()
                            process.wait()
                        os.close(master)
                        os.close(slave)
                else:
                    program = {'commands': [], 'byte_commands': [list(command), list(b'write! saved')],
                               'observe_register_bytes': True, 'observed_options': ['report']}
                    (case / 'program.json').write_text(json.dumps(program))
                    process = subprocess.run([str(DRIVER), 'base', 'program.json', '--commands'],
                                             cwd=case, capture_output=True, timeout=15)
                    assert process.returncode == 0, process.stderr
                    state = json.loads(process.stdout)
                    row[side] = {'saved': list((case / 'saved').read_bytes()), 'state': state}
                assert all(fingerprint(case / name) == before[name] for name in original)
            row['main'] = run_main(work / f'{index}-main', command)
            assert row['main']['saved'] == list(saved), row
            native, rust = row['native'], row['rust']
            state = rust['state']
            assert native['saved'] == rust['saved'] == list(saved), row
            assert native['error'] == list(error), row
            assert native['cursor'] == state['cursor'] == [1, 1], row
            assert native['report'] == state['options']['report']['local'] == 9, row
            assert native['name'] == state['register_bytes']['%'][0] == list(b'target'), row
            output = bytes(state['byte_command_output'][0])
            assert output.endswith(error) if error else b'E492:' not in output, row
            row['matched'] = True
            OUTPUT.write_text(json.dumps({'fingerprints': fingerprints, 'vim_version': VERSION, 'rows': rows}))
finally:
    OUTPUT.write_text(json.dumps({'fingerprints': fingerprints, 'vim_version': VERSION, 'rows': rows}))
    assert all(fingerprint(Path(name)) == value for name, value in fingerprints.items())
assert len(rows) == 6 and all(row['matched'] for row in rows)
print('Raw edit +command: 6 Native/Main PTY saves/TTY and Native/driver errors, cursor, outer tails matched', flush=True)
