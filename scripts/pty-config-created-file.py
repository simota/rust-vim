#!/usr/bin/env python3
"""設定で本文を作った場合の起動argument遅延読込をNative/Mainで比較する。"""
import argparse
import fcntl
import hashlib
import json
import os
from pathlib import Path
import pty
import select
import signal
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
OUTPUT = Path(os.environ.get('RV_CONFIG_CREATED_OBSERVATIONS', ROOT / 'target/config-created-file-pty.json'))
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
CASES = [
    ('plain', TEXT, b'', TEXT),
    ('insert', TEXT, b'normal! iZ\n', b'Z\nnext\nlast\nend\n'),
    ('open', TEXT, b'normal! oZ\n', b'abc\nZ\nnext\nlast\nend\n'),
    ('two-commands', TEXT, b'normal! iZ\nnormal! oY\n', b'Z\nY\nnext\nlast\nend\n'),
    ('repeat-open', TEXT, b'normal! 2oZ\n', b'abc\nZ\nZ\nnext\nlast\nend\n'),
    ('undo', TEXT, b'normal! iZ\nnormal! u\n', b''),
    ('empty-insert', TEXT, b'normal! i\n', TEXT),
    ('ascii-101', TEXT, b'normal! i'+b'Z'*101+b'\n', b'Z'*101+b'\nnext\nlast\nend\n'),
    ('unicode', TEXT, 'normal! i界Y\n'.encode(), '界Y\nnext\nlast\nend\n'.encode()),
    ('missing', None, b'normal! iZ\n', b'Z\n'),
    ('empty-file', b'', b'normal! iZ\n', b'Z\n'),
]
assert len(CASES) == 11
CASES += [
    ('motion', TEXT, b'normal! l\n', TEXT),
    ('explicit-same', TEXT, b'edit @SRC@\n', TEXT),
    ('explicit-other', TEXT, b'edit @OTHER@\n', b'other\nsecond\n'),
    ('insert-then-edit', TEXT, b'normal! iZ\nedit! @OTHER@\n', b'other\nsecond\n'),
    ('width-20', TEXT, b'normal! iZ\n', b'Z\nnext\nlast\nend\n'),
    ('width-40', TEXT, b'normal! iZ\n', b'Z\nnext\nlast\nend\n'),
]

assert len(CASES) == 17
CASES += [
    ('directory', 'directory', b'normal! iZ\n', b'Z\n'),
    ('directory-then-open', 'directory', b'normal! iZ\nnormal! oY\n', b'Z\nY\n'),
]

assert len(CASES) == 19
CASES += [
    ('insert-ctrl-c', TEXT, b'normal! iZ\n', b'Z\nnext\nlast\nend\n'),
    ('undo-ctrl-c', TEXT, b'normal! iZ\nnormal! u\n', b''),
    ('insert-sigint', TEXT, b'normal! iZ\n', b'Z\nnext\nlast\nend\n'),
    ('undo-sigint', TEXT, b'normal! iZ\nnormal! u\n', b''),
]

assert len(CASES) == 23
CASES += [
    ('long-name-80', TEXT, b'normal! iZ\n', b'Z\nnext\nlast\nend\n'),
    ('long-name-20', TEXT, b'normal! iZ\n', b'Z\nnext\nlast\nend\n'),
]


assert len(CASES) == 25
CASES += [
    ('edit-current', TEXT, b'edit %\n', TEXT),
    ('edit-number', TEXT, b'edit #1\n', TEXT),
    ('edit-absolute', TEXT, b'edit %:p\n', TEXT),
    ('edit-default', TEXT, b'edit\n', TEXT),
]

assert len(CASES) == 29
CASES += [
    ('startup-read-other', TEXT, b'read @OTHER@\n', b'abc\nother\nsecond\nnext\nlast\nend\n'),
    ('startup-read-zero', TEXT, b'0read @OTHER@\n', b'other\nsecond\nabc\nnext\nlast\nend\n'),
    ('startup-read-undo', TEXT, b'read @OTHER@\nnormal! u\n', b'abc\n'),
    ('startup-read-empty', TEXT, b'read @OTHER@\n', b'abc\nnext\nlast\nend\n'),
    ('startup-read-missing', TEXT, b'read @OTHER@.missing\n', b'abc\nnext\nlast\nend\n'),
    ('startup-read-other-then-open', TEXT, b'read @OTHER@\nnormal! oY\n', b'abc\nother\nY\nsecond\nnext\nlast\nend\n'),
    ('startup-read-self', TEXT, b'read %\n', b'abc\nabc\nnext\nlast\nend\nnext\nlast\nend\n'),
    ('startup-read-zero-undo', TEXT, b'0read @OTHER@\nnormal! u\n', b'end\n'),
    ('startup-arg-dos', b'abc\r\nnext\r\nlast\r\nend\r\n', b'read @OTHER@\n', b'abc\r\nother\r\nsecond\r\nnext\r\nlast\r\nend\r\n'),
    ('startup-other-dos', TEXT, b'read @OTHER@\n', b'abc\nother\nsecond\nnext\nlast\nend\n'),
    ('startup-other-noeol', TEXT, b'read @OTHER@\n', b'abc\nother\nsecond\nnext\nlast\nend\n'),
]
CASES += [('fileinfo-' + label, original, b'set shm+=F\n' + config, expected)
          for label, original, config, expected in CASES if label in {
              'startup-read-other', 'startup-read-zero', 'startup-read-self',
              'startup-read-missing', 'startup-arg-dos',
          }]

observations = []
for label, original, config, expected in CASES:
    row = {'label': label, 'config': list(config), 'expected': list(expected)}
    for who, native in [('native', True)] + ([] if NATIVE_ONLY else [('rust', False)]):
        with tempfile.TemporaryDirectory(prefix='rv-config-created-') as directory:
            root = Path(directory)
            source_name = 'source-'+90*'x' if label.startswith('long-name-') else 'source'
            source, saved, rc = root / source_name, root / 'saved', root / 'init.vim'
            if original == 'directory':
                source.mkdir()
            elif original is not None:
                source.write_bytes(original)
            other = root / 'other'
            other.write_bytes({'startup-read-empty': b'', 'startup-other-dos': b'other\r\nsecond\r\n', 'startup-other-noeol': b'other\nsecond'}.get(label, b'other\nsecond\n'))
            runtime_config = config.replace(b'@SRC@', str(source).encode()).replace(b'@OTHER@', str(other).encode())
            rc.write_bytes(runtime_config)
            cols = int(label.rsplit('-',1)[1]) if label.startswith(('width-', 'long-name-')) else 80
            master, slave = pty.openpty()
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, cols, 0, 0))
            before = termios.tcgetattr(slave)
            raw = bytearray()
            args = [VIM, '--noplugin', '-Nu', str(rc), '-N', '-n', '-i', 'NONE'] if native else [BINARY, '-u', str(rc)]
            process = subprocess.Popen(args+[str(source)], stdin=slave, stdout=slave, stderr=slave,
                                       env={**os.environ, 'HOME': str(root), 'TERM': 'xterm-256color', 'LD_PRELOAD': str(CLOCK)})
            def pump(seconds):
                end = time.monotonic() + seconds
                while time.monotonic() < end:
                    if select.select([master], [], [], min(.01, max(0, end-time.monotonic())))[0]:
                        raw.extend(os.read(master, 65536))
            def screen():
                full = json.loads(subprocess.check_output([SCREEN], input=json.dumps([list(raw), [[0,24,cols]]]).encode(), timeout=10))
                return {'cursor': full['cursor'], 'rows': [''.join(x).rstrip().replace(directory, '<root>') for x in full['grid']]}
            def wait_for_frame_change(previous, deadline):
                while time.monotonic() < deadline:
                    pump(.15)
                    current = screen()
                    if current != previous:
                        return current
                raise AssertionError(previous)
            try:
                pump(.3)
                initial = screen()
                acknowledgements = []
                deadline = time.monotonic() + 10
                if label.endswith('-sigint'):
                    os.kill(process.pid, signal.SIGINT)
                    pump(.15)
                    acknowledgements.append(screen())
                    os.write(master, b'\r')
                    pump(.15)
                    acknowledgements.append(screen())
                else:
                    current = initial
                    while any('Press ENTER' in line for line in current['rows']):
                        os.write(master, b'\x03' if label.endswith('-ctrl-c') else b'\r')
                        current = wait_for_frame_change(current, deadline)
                        acknowledgements.append(current)
                before_save = screen()
                os.write(master, (':wq! ++enc=utf-8 '+str(saved)+'\r').encode())
                deadline = time.monotonic() + 10
                while process.poll() is None:
                    assert time.monotonic() < deadline, screen()
                    pump(.02)
                row[who] = {'initial': initial, 'acknowledgements': acknowledgements, 'before_save': before_save,
                            'saved': list(saved.read_bytes()), 'source': 'directory' if source.is_dir() else list(source.read_bytes()) if source.exists() else None,
                            'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before, 'raw': list(raw)}
                OUTPUT.with_name(OUTPUT.stem+'-partial.json').write_text(json.dumps({'previous': observations, 'current': row}))
                assert row[who]['exit'] == 0 and row[who]['restored']
                assert row[who]['source'] == ('directory' if original == 'directory' else None if original is None else list(original))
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
assert len(CASES) == len(observations) == 45
assert not any(row['differences'] for row in observations)
print(f'Config-created file: {len(observations)} Native goldens' + ('' if NATIVE_ONLY else ' and Root frame/ACK/saved-byte comparisons') + ' passed', flush=True)
