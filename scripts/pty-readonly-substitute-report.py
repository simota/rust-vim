#!/usr/bin/env python3
"""readonly置換のreport・生成入力・単複数形を実Main/Nativeで比較する。"""
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import resource
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
VERSION = subprocess.check_output([VIM, '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
BINARY = str(Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve())
SCREEN = str(ROOT / 'target/debug/examples/command-screen')
WARNING = 'W10: Warning: Changing a readonly file'
CASES = []
for report in [0, 1, 2, 3, 10]:
    for shape, original in [('one', b'ROWa\n'), ('single-many', b'ROWaaa\n'), ('many', b'ROWaa\nba\n')]:
        for source in ['typed', 'mapped', 'global', 'mapped-global']:
            sub = 'g/a/s/a/A/g' if 'global' in source else '%s/a/A/g'
            setup = f':set report={report}\r'.encode()
            if source.startswith('mapped'):
                setup += f':nnoremap Q :{sub}<CR>\r'.encode()
                command = b'Q'
            else:
                command = (':' + sub + '\r').encode()
            CASES.append((f'{shape}-{source}-report{report}', command, b'', b'', original, setup))


def plain(raw):
    return re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw)


def observe(case, signal_byte, native):
    label, command, answers, after, original, setup = case
    with tempfile.TemporaryDirectory(prefix='rv-w10-sub-pty-') as directory:
        source, saved = Path(directory) / 'source', Path(directory) / 'saved'
        source.write_bytes(original)
        source.chmod(0o444)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        raw = bytearray()

        def own_terminal():
            resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        args = [VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else [BINARY]
        process = subprocess.Popen(args + [str(source)], stdin=slave, stdout=slave,
                                   stderr=slave, preexec_fn=own_terminal,
                                   env={**os.environ, 'TERM': 'xterm-256color'})

        def pump(duration):
            end = time.monotonic() + duration
            while time.monotonic() < end:
                if select.select([master], [], [], min(.01, max(0, end - time.monotonic())))[0]:
                    raw.extend(os.read(master, 65536))

        def wait(predicate):
            end = time.monotonic() + 10
            while not predicate():
                if process.poll() is not None:
                    assert predicate(), bytes(raw[-1500:])
                    return
                assert time.monotonic() < end, bytes(raw[-1500:])
                pump(.02)

        def screen():
            full = json.loads(subprocess.check_output([SCREEN, '--full'], input=bytes(raw), timeout=10))
            return {'cursor': full['cursor'],
                    'rows': [''.join(row).rstrip() for row in full['grid']]}

        try:
            wait(lambda: original.split(b'\n')[0] in plain(raw) and not termios.tcgetattr(slave)[3] & termios.ISIG)
            os.write(master, setup)
            pump(.2)
            offset = len(raw)
            start = time.monotonic()
            os.write(master, command)
            if answers:
                pump(.12)
                os.write(master, answers)
            wait(lambda: WARNING.encode() in plain(raw[offset:]) and termios.tcgetattr(slave)[3] & termios.ISIG)
            pump(.12)
            during = screen()
            attributes = termios.tcgetattr(slave)
            assert not attributes[3] & (termios.ICANON | termios.ECHO)
            assert attributes[3] & termios.ISIG
            assert source.read_bytes() == original
            if signal_byte:
                os.write(master, signal_byte)
            wait(lambda: not termios.tcgetattr(slave)[3] & termios.ISIG)
            resumed = time.monotonic() - start
            assert (resumed < .8 if signal_byte else .8 < resumed < 2.5), resumed
            pump(.2)
            if after and signal_byte != b'\x03':
                os.write(master, after)
                pump(.2)
            post = screen()
            # hit-enterだけに応答し、通常状態へ余計な移動キーを入れない。
            if 'Press ENTER' in post['rows'][-1]:
                os.write(master, b'\r')
                pump(.2)
            acknowledged = screen()
            os.write(master, (':wq! ++enc=utf-8 ' + str(saved) + '\r').encode())
            wait(lambda: process.poll() is not None)
            row = {'native': native, 'label': label, 'signal': list(signal_byte),
                   'during': during, 'post': post, 'acknowledged': acknowledged,
                   'seconds': resumed, 'saved': list(saved.read_bytes()),
                   'source': list(source.read_bytes()), 'exit': process.wait(),
                   'restored': termios.tcgetattr(slave) == before, 'raw': list(raw)}
            assert row['exit'] == 0 and row['restored'] and source.read_bytes() == original
            expected = original if signal_byte == b'\x03' else original.replace(b'a', b'A')
            assert bytes(row['saved']) == expected
            return row
        except BaseException:
            (ROOT / 'target/readonly-substitute-report-pty-unexpected.json').write_text(json.dumps({
                'label': label, 'signal': list(signal_byte), 'native': native,
                'exit': process.poll(), 'raw': list(raw),
            }))
            raise
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


rows, failures = [], []
output = ROOT / 'target/readonly-substitute-report-pty.json'
for case in CASES:
    for signal_byte in [b'', b'\x03', b'\x1c']:
        native = observe(case, signal_byte, True)
        actual = observe(case, signal_byte, False)
        differences = [key for key in ['saved', 'source', 'exit', 'restored'] if native[key] != actual[key]]
        for phase in ['during', 'post', 'acknowledged']:
            for key in ['cursor', 'rows']:
                # 常時表示するstatus行は既存のUI設計のため本文/警告検査から除く。
                a, b = native[phase][key], actual[phase][key]
                if key == 'rows':
                    if phase == 'during' or 'Press ENTER' not in a[-1]:
                        a, b = a[:22] + a[23:], b[:22] + b[23:]
                if a != b:
                    differences.append(phase + '.' + key)
        row = {'native': native, 'rust': actual, 'differences': differences}
        rows.append(row)
        if differences:
            failures.append({'label': case[0], 'signal': list(signal_byte), 'differences': differences})
        output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows, 'failures': failures}, ensure_ascii=False))
        print(case[0], list(signal_byte), differences, flush=True)
assert len(rows) == 180
assert not failures, failures
print('Readonly substitute report: 180 Main/Native PTY pairs matched', flush=True)
