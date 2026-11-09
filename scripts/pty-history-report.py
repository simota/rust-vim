#!/usr/bin/env python3
"""履歴情報/ACKの実待機・signal・画面・保存・端末復元をNative/Mainで照合する。"""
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
TEXT = b'abcdef\nnext\n'
PRELUDE = b'xxx:w\r:set ro\r'
CASES = [
    ('normal-u', TEXT, PRELUDE, b'u'),
    ('normal-count', TEXT, PRELUDE, b'9u'),
    ('normal-redo', TEXT, b'xxx3u:set ro\r', b'9\x12'),
    ('normal-earlier', TEXT, PRELUDE, b'9g-'),
    ('normal-later', TEXT, b'xxx3u:set ro\r', b'9g+'),
    ('ex-undo', TEXT, PRELUDE, b':undo\r'),
    ('ex-number', TEXT, PRELUDE, b':undo 0\r'),
    ('ex-file', TEXT, PRELUDE, b':earlier 1f\r'),
    ('ex-time', TEXT, PRELUDE, b':earlier 9s\r'),
    ('bar-edit', TEXT, PRELUDE, b':undo|normal! x\r'),
    ('bar-undo', TEXT, PRELUDE, b':undo|undo\r'),
    ('bar-normal', TEXT, PRELUDE, b':undo|normal! u\r'),
    ('global', TEXT, PRELUDE, b':g/./undo\r'),
    ('global-time', TEXT, PRELUDE, b':g/./earlier 9s\r'),
    ('lower-row', b''.join(f'abcdef{n}\n'.encode() for n in range(8)),
     b'3jxxx:w\r:set ro\r', b':undo\r'),
    ('ordinary-u', TEXT, b'xxx', b'u', False),
    ('ordinary-count', TEXT, b'xxx', b'9u', False),
    ('ordinary-redo', TEXT, b'xxx3u', b'9\x12', False),
    ('oldest', TEXT, b'', b'u', False),
    ('newest', TEXT, b'', b'\x12', False),
    ('empty-earlier', TEXT, b'', b'g-', False),
    ('reused-entry', TEXT, b':normal! xjxkx\r', b'u', False),
    ('one-deleted-line', TEXT, b'dd', b'u', False),
    ('two-deleted-lines', TEXT, b'2dd', b'u', False),
    ('dummy-row', TEXT, b'2ddo\x1b', b'u', False),
    ('ordinary-bar', TEXT, b'xxx', b':undo|undo\r', False),
    ('ordinary-normal', TEXT, b'xxx', b':normal! uu\r', False),
    ('ordinary-global', TEXT, b'xxx', b':g/./undo\r', False),
    ('global-zero-time', TEXT, PRELUDE, b':g/./earlier 0s\r', False),

]


def plain(raw):
    return re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw)


def observe(case, signal_byte, native):
    label, original, prelude, command = case[:4]
    warning_expected = len(case) == 4 or case[4]
    answers = after = b''
    with tempfile.TemporaryDirectory(prefix='rv-w10-sub-pty-') as directory:
        source, saved = Path(directory) / 'source', Path(directory) / 'saved'
        source.write_bytes(original)
        source.chmod(0o644)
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
            os.write(master, prelude)
            pump(.2)
            original = source.read_bytes()
            offset = len(raw)
            start = time.monotonic()
            os.write(master, command)
            if answers:
                pump(.12)
                os.write(master, answers)
            if warning_expected:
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
            else:
                pump(.2)
                assert WARNING.encode() not in plain(raw[offset:])
                assert not termios.tcgetattr(slave)[3] & termios.ISIG
                during = None
                resumed = time.monotonic() - start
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
            return row
        except BaseException:
            (ROOT / 'target/history-report-pty-unexpected.json').write_text(json.dumps({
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

def normalized_rows(screen, during):
    rows = [re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in screen['rows']]
    # 既存の常設status行だけを、ACKに使われていないとき除く。
    if during or 'Press ENTER' not in rows[-1]:
        rows = rows[:22] + rows[23:]
    return rows


rows, failures = [], []
output = ROOT / 'target/history-report-pty.json'
for case in CASES:
    for signal_byte in ([b'', b'\x03'] if len(case) == 4 or case[4] else [b'']):
        try:
            native = observe(case, signal_byte, True)
            actual = observe(case, signal_byte, False)
        except AssertionError as error:
            unexpected = json.loads((ROOT / 'target/history-report-pty-unexpected.json').read_text())
            rows.append({'unexpected': unexpected, 'error': str(error)})
            failures.append({'label': case[0], 'signal': list(signal_byte), 'differences': ['observation failed']})
            output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows, 'failures': failures}, ensure_ascii=False))
            print(case[0], list(signal_byte), 'observation failed', flush=True)
            continue
        differences = [key for key in ['saved', 'source', 'exit', 'restored'] if native[key] != actual[key]]
        for phase in ['during', 'post', 'acknowledged']:
            if phase == 'during' and native[phase] is None and actual[phase] is None:
                continue
            if native[phase]['cursor'] != actual[phase]['cursor']:
                differences.append(phase + '.cursor')
            if normalized_rows(native[phase], phase == 'during') != normalized_rows(actual[phase], phase == 'during'):
                differences.append(phase + '.rows')
        rows.append({'native': native, 'rust': actual, 'differences': differences})
        if differences:
            failures.append({'label': case[0], 'signal': list(signal_byte), 'differences': differences})
        output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows, 'failures': failures}, ensure_ascii=False))
        print(case[0], list(signal_byte), differences, flush=True)
assert len(rows) == 44
assert not failures, failures
print('History report: 44 Main/Native PTY pairs matched', flush=True)
