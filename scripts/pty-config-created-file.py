#!/usr/bin/env python3
"""設定で本文を作った場合の起動argument遅延読込をNative/Mainで比較する。"""
# TODO(agent): UNVERIFIED — Rootの遅延読込境界が未実装。Native11/Root比較は有効redとして保持する。
import argparse
import fcntl
import json
import os
from pathlib import Path
import pty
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
OUTPUT = Path(os.environ.get('RV_CONFIG_CREATED_OBSERVATIONS', ROOT / 'target/config-created-file-pty.json'))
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
observations = []
for label, original, config, expected in CASES:
    row = {'label': label, 'config': list(config), 'expected': list(expected)}
    for who, native in [('native', True)] + ([] if NATIVE_ONLY else [('rust', False)]):
        with tempfile.TemporaryDirectory(prefix='rv-config-created-') as directory:
            root = Path(directory)
            source, saved, rc = root / 'source', root / 'saved', root / 'init.vim'
            if original is not None:
                source.write_bytes(original)
            rc.write_bytes(config)
            master, slave = pty.openpty()
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
            before = termios.tcgetattr(slave)
            raw = bytearray()
            args = [VIM, '-Nu', str(rc), '-N', '-n', '-i', 'NONE'] if native else [BINARY, '-u', str(rc)]
            process = subprocess.Popen(args+[str(source)], stdin=slave, stdout=slave, stderr=slave,
                                       env={**os.environ, 'HOME': str(root), 'TERM': 'xterm-256color'})
            def pump(seconds):
                end = time.monotonic() + seconds
                while time.monotonic() < end:
                    if select.select([master], [], [], min(.01, max(0, end-time.monotonic())))[0]:
                        raw.extend(os.read(master, 65536))
            def screen():
                full = json.loads(subprocess.check_output([SCREEN, '--full'], input=raw, timeout=10))
                return {'cursor': full['cursor'], 'rows': [''.join(x).rstrip().replace(directory, '<root>') for x in full['grid']]}
            try:
                pump(.3)
                initial = screen()
                acknowledgements = []
                deadline = time.monotonic() + 10
                while any('Press ENTER' in line for line in screen()['rows']):
                    assert time.monotonic() < deadline, screen()
                    os.write(master, b'\r')
                    pump(.15)
                    acknowledgements.append(screen())
                before_save = screen()
                os.write(master, (':wq! ++enc=utf-8 '+str(saved)+'\r').encode())
                deadline = time.monotonic() + 10
                while process.poll() is None:
                    assert time.monotonic() < deadline, screen()
                    pump(.02)
                row[who] = {'initial': initial, 'acknowledgements': acknowledgements, 'before_save': before_save,
                            'saved': list(saved.read_bytes()), 'source': list(source.read_bytes()) if source.exists() else None,
                            'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before, 'raw': list(raw)}
                OUTPUT.with_name(OUTPUT.stem+'-partial.json').write_text(json.dumps({'previous': observations, 'current': row}))
                assert row[who]['exit'] == 0 and row[who]['restored']
                assert row[who]['source'] == (None if original is None else list(original))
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
    row['differences'] = [] if NATIVE_ONLY else [key for key in ['saved','source','exit','restored'] if row['native'][key] != row['rust'][key]]
    observations.append(row)
    OUTPUT.write_text(json.dumps({'vim_version': VERSION, 'native_only': NATIVE_ONLY, 'observations': observations}))
    print(label, row['differences'], flush=True)
assert len(CASES) == len(observations) == 11
assert not any(row['differences'] for row in observations)
print('Config-created file: 11 Native goldens' + ('' if NATIVE_ONLY else ' and Root saved-byte comparisons') + ' passed', flush=True)
