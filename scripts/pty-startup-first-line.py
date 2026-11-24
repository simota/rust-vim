#!/usr/bin/env python3
"""起動設定中のread・置換・global・putの遅延読込とundoをNative/Mainで比較する。"""
import argparse
import fcntl
import hashlib
import json
import os
from pathlib import Path
import pty
import select
import shutil
import struct
import subprocess
import sys
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
VERSION = subprocess.check_output([VIM, '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
BINARY = str(Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve())
SCREEN = str(ROOT / 'target/debug/examples/command-wrap-screen')
OUTPUT = Path(os.environ.get('RV_STARTUP_FIRST_LINE_OBSERVATIONS', ROOT / 'target/startup-first-line-pty.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
CLOCK = OUTPUT.with_name(OUTPUT.stem+'-clock.so')
subprocess.run(['cc', '-Wall', '-Wextra', '-Werror', '-shared', '-fPIC',
                str(ROOT / 'scripts/support/startup-wall-clock.c'), '-ldl', '-o', str(CLOCK)], check=True)
CLOCK_SHA = hashlib.sha256(CLOCK.read_bytes()).hexdigest()
subprocess.run([sys.executable, '-c',
                'import time; assert time.time() == 1000; before = time.monotonic(); '
                'time.sleep(.02); assert time.monotonic() - before >= .02'],
               env={**os.environ, 'LD_PRELOAD': str(CLOCK)}, check=True)
NATIVE_ONLY = argparse.ArgumentParser()
NATIVE_ONLY.add_argument('--native-only', action='store_true')
NATIVE_ONLY = NATIVE_ONLY.parse_args().native_only
TEXT = b'abc\nnext\nlast\nend\n'
ACK = 'Press ENTER or type command to continue'
CASES = [
    ('read-other', TEXT, b'read @OTHER@\n', b'abc\nother\nsecond\nnext\nlast\nend\n'),
    ('read-zero', TEXT, b'0read @OTHER@\n', b'other\nsecond\nabc\nnext\nlast\nend\n'),
    ('read-undo', TEXT, b'read @OTHER@\nnormal! u\n', b'abc\n'),
    ('read-empty', TEXT, b'read @OTHER@\n', TEXT),
    ('read-missing', TEXT, b'read @OTHER@.missing\n', TEXT),
    ('read-other-then-open', TEXT, b'read @OTHER@\nnormal! oY\n', b'abc\nother\nY\nsecond\nnext\nlast\nend\n'),
    ('read-self', TEXT, b'read %\n', b'abc\nabc\nnext\nlast\nend\nnext\nlast\nend\n'),
    ('read-zero-undo', TEXT, b'0read @OTHER@\nnormal! u\n', b'end\n'),
    ('substitute', TEXT, b's/^/Z/\n', b'Z\nnext\nlast\nend\n'),
    ('substitute-undo', TEXT, b's/^/Z/\nnormal! u\n', b'\nnext\nlast\nend\n'),
    ('global-insert', TEXT, b'g/^/normal! iZ\n', TEXT),
    ('global-read', TEXT, b'g/^/read @OTHER@\n', TEXT),
    ('inverse-insert', TEXT, b'v/x/normal! iZ\n', TEXT),
    ('inverse-read', TEXT, b'v/x/read @OTHER@\n', TEXT),
]

CASES += [
    ('put-filename', TEXT, b'normal! "%p\n', b'source\nnext\nlast\nend\n'),
    ('put-filename-before', TEXT, b'normal! "%P\n', b'source\nnext\nlast\nend\n'),
    ('put-filename-undo', TEXT, b'normal! "%p\nnormal! u\n', b''),
]
CASES += [
    ('put-yanked-blank', TEXT, b'normal! yy\nnormal! p\n', b'abc\n\nnext\nlast\nend\n'),
    ('put-yanked-blank-before', TEXT, b'normal! yy\nnormal! P\n', b'\nabc\nnext\nlast\nend\n'),
    ('put-yanked-blank-undo', TEXT, b'normal! yy\nnormal! p\nnormal! u\n', b''),
    ('put-dos', b'abc\r\nnext\r\nlast\r\nend\r\n', b'normal! "%p\n', b'source\r\nnext\r\nlast\r\nend\r\n'),
    ('put-binary-noeol', b'abc', b'set bin\nnormal! "%p\n', b'source'),
    ('put-yanked-binary-noeol', b'abc', b'set bin\nnormal! yy\nnormal! p\n', b'abc\n'),
]

for pattern_name, pattern in [('any', br'\_.*'), ('space', br'\_s*'), ('optional-newline', br'\n\?')]:
    for split, replacement in [(False, b'Z'), (True, br'Z\rY')]:
        for undo in [False, True]:
            config = b's/' + pattern + b'/' + replacement + b'/\n'
            if undo:
                config += b'normal! u\n'
            expected = (TEXT if split else b'\nnext\nlast\nend\n') if undo else (b'Z\nY\nnext\nlast\nend\n' if split else b'Z\nnext\nlast\nend\n')
            CASES.append((f'multiline-{pattern_name}-{split}-{undo}', TEXT, config, expected))

observations = []
for label, original, config, expected in CASES:
    row = {'label': label, 'config': list(config), 'expected': list(expected)}
    for who, native in [('native', True)] + ([] if NATIVE_ONLY else [('rust', False)]):
        with tempfile.TemporaryDirectory(prefix='rv-config-created-') as directory:
            root = Path(directory)
            source, saved, rc = root / 'source', root / 'saved', root / 'init.vim'
            source.write_bytes(original)
            other = root / 'other'
            other.write_bytes(b'' if label == 'read-empty' else b'other\nsecond\n')
            rc.write_bytes(config.replace(b'@OTHER@', str(other).encode()))
            master, slave = pty.openpty()
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
            before = termios.tcgetattr(slave)
            raw = bytearray()
            args = [VIM, '-Nu', str(rc), '-N', '-n', '-i', 'NONE'] if native else [BINARY, '-u', str(rc)]
            process = subprocess.Popen(args+(['source'] if label.startswith('put-') else [str(source)]), cwd=root if label.startswith('put-') else None, stdin=slave, stdout=slave, stderr=slave,
                                       env={**os.environ, 'HOME': str(root), 'TERM': 'xterm-256color', 'LD_PRELOAD': str(CLOCK)})
            def pump(seconds):
                end = time.monotonic() + seconds
                while time.monotonic() < end:
                    if select.select([master], [], [], min(.01, max(0, end-time.monotonic())))[0]:
                        raw.extend(os.read(master, 65536))
            def screen():
                full = json.loads(subprocess.check_output([SCREEN], input=json.dumps([list(raw), [[0,24,80]]]).encode(), timeout=10))
                return {'cursor': full['cursor'], 'rows': [''.join(x).rstrip().replace(directory, '<root>') for x in full['grid']]}
            def wait_frame(ready):
                deadline = time.monotonic() + 10
                frame = screen()
                while not ready(frame):
                    assert time.monotonic() < deadline and process.poll() is None, (label, who, frame)
                    pump(.025)
                    frame = screen()
                return frame

            expected_rows = expected.decode().splitlines() or ['']
            def body_ready(frame):
                rows = frame['rows']
                return rows[:len(expected_rows)] == expected_rows and rows[-2] == '~'

            try:
                pump(.3)
                if label.startswith(('global-', 'inverse-')):
                    initial = before_save = wait_frame(body_ready)
                    acknowledgements = []
                else:
                    initial = wait_frame(lambda frame: frame['rows'][frame['cursor'][1]] == ACK)
                    os.write(master, b'\r')
                    pump(.15)
                    before_save = wait_frame(body_ready)
                    acknowledgements = [before_save]
                os.write(master, (':wq! ++enc=utf-8 '+str(saved)+'\r').encode())
                deadline = time.monotonic() + 10
                while process.poll() is None:
                    assert time.monotonic() < deadline, screen()
                    pump(.02)
                row[who] = {'initial': initial, 'acknowledgements': acknowledgements, 'before_save': before_save,
                            'saved': list(saved.read_bytes()), 'source': list(source.read_bytes()),
                            'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before, 'raw': list(raw)}
                OUTPUT.with_name(OUTPUT.stem+'-partial.json').write_text(json.dumps({'previous': observations, 'current': row}))
                assert row[who]['exit'] == 0 and row[who]['restored']
                assert row[who]['source'] == list(original)
                if native:
                    assert bytes(row[who]['saved']) == expected, (label, row[who]['saved'])
            except BaseException:
                OUTPUT.with_name(OUTPUT.stem+'-unexpected.json').write_text(json.dumps({'previous':observations,'current':row,'raw':list(raw),'screen':screen()}))
                raise
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait()
                os.close(master)
                os.close(slave)
    row['differences'] = [] if NATIVE_ONLY else [key for key in ['saved','source','exit','restored','initial','acknowledgements','before_save'] if row['native'][key] != row['rust'][key]]
    observations.append(row)
    OUTPUT.write_text(json.dumps({'vim_version': VERSION, 'native_only': NATIVE_ONLY, 'wall_clock': 1000, 'clock_sha256': CLOCK_SHA, 'observations': observations}))
    print(label, row['differences'], flush=True)
assert len(CASES) == len(observations) == 35

assert not any(row['differences'] for row in observations)
print('Startup first-line edits: 35 Native goldens' + ('' if NATIVE_ONLY else ' and Root frame/ACK/saved-byte comparisons') + ' passed', flush=True)
