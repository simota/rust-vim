#!/usr/bin/env python3
"""起動file報告・移動/再描画/resizeと独立保存byteをNative/Mainで比較する。"""
from pathlib import Path
import fcntl
import json
import os
import pty
import select
import shutil
import signal
import struct
import subprocess
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
assert subprocess.check_output([VIM, '--version']).startswith(b'VIM - Vi IMproved 8.2 ')
BINARY = str(Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve())
SCREEN = str(ROOT / 'target/debug/examples/command-wrap-screen')
TEXT = b'abcdef\nlast\n'
DENSE_TEXT = b''.join(f'row-{line:02}\n'.encode() for line in range(1, 37))
CASES = [('ascii', TEXT), ('empty', b''), ('dos', b'abcdef\r\nlast\r\n'),
         ('missing', None), ('noeol', b'abcdef\nlast'), ('bom', b'\xef\xbb\xbf'+TEXT),
         ('bom-only', b'\xef\xbb\xbf'), ('readonly', TEXT), ('indented', b'  abc\nlast\n'),
         ('outside-home', TEXT), ('home-boundary', TEXT), ('cwd-child', TEXT)]
CASES += [(f'width-{cols}', TEXT) for cols in [20, 40, 80]]
OUTPUT = Path(os.environ.get('RV_STARTUP_FILE_REPORT_OUTPUT', ROOT / 'target/startup-file-report-pty.json'))
assert len(CASES) == 15
CASES += [('record', TEXT), ('command-record', TEXT), ('missing-directory', None)]
CASES += [(f'width-{cols}', TEXT) for cols in [10, 11, 12]]
CASES += [(f'width-{cols}-long-name', DENSE_TEXT) for cols in [8, 9, 10]]
results = []
for index, (label, original) in enumerate(CASES):
    row = {'label': label}
    for who, native in [('native', True), ('rust', False)]:
        with tempfile.TemporaryDirectory(prefix='rv-startup-report-') as directory:
            root = Path(directory)
            long_name = label.endswith('-long-name')
            home = root / 'home' if long_name or label in ['outside-home', 'home-boundary'] else root
            home.mkdir(exist_ok=True)
            source = root / 'source' if label != 'home-boundary' else root / 'home-too/source'
            if label == 'missing-directory':
                source = root / 'missing' / 'source'
            else:
                source.parent.mkdir(exist_ok=True)
            saved = root / 'saved'
            if original is not None:
                source.write_bytes(original)
                source.chmod(0o444 if label == 'readonly' else 0o644)
            cols = int(label.split('-')[1]) if label.startswith('width-') else 80
            master, slave = pty.openpty()
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, cols, 0, 0))
            before = termios.tcgetattr(slave)
            raw = bytearray()
            args = [VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else [BINARY, '-u', 'NONE']
            process = subprocess.Popen(args+[str(source)], stdin=slave, stdout=slave, stderr=slave,
                                       cwd=root if label == 'cwd-child' else ROOT,
                                       env={**os.environ, 'HOME': str(home), 'TERM': 'xterm-256color'})
            def pump(duration):
                end = time.monotonic() + duration
                while time.monotonic() < end:
                    if select.select([master], [], [], min(.01, max(0, end-time.monotonic())))[0]:
                        raw.extend(os.read(master, 65536))
            def screen():
                full = json.loads(subprocess.check_output([SCREEN], input=json.dumps([list(raw), [[0,24,cols]]]).encode()))
                return {'cursor': full['cursor'],
                        'rows': [''.join(line).rstrip().replace(directory, '<root>') for line in full['grid']]}
            def send(keys):
                os.write(master, keys)
                pump(.15)
                return screen()
            try:
                deadline = time.monotonic() + 10
                first = '' if original in [None, b'', b'\xef\xbb\xbf'] else '  abc' if label == 'indented' else 'abcdef'
                if long_name:
                    first = 'row-01'
                while True:
                    pump(.02)
                    initial = screen()
                    if initial['rows'][0] == first and not termios.tcgetattr(slave)[3] & termios.ISIG:
                        break
                    assert time.monotonic() < deadline, initial
                pump(.1)
                initial = screen()
                if label == 'missing-directory':
                    assert initial['rows'][-1].endswith('[New DIRECTORY]'), initial
                moved = send(b'qalq0' if label == 'record' else b':set noro\rqalq0' if label == 'command-record' else b'l')
                if label.startswith('width-'):
                    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, cols, 0, 0))
                    os.kill(process.pid, signal.SIGWINCH)
                    pump(.2)
                resized = screen()
                redrawn = send(b'\x0c')
                # 報告を採取してから、noeol保存の既定fixendoflineだけを抑える。
                if label == 'noeol':
                    send(b':set bin\r')
                os.write(master, (':wq! ++enc=utf-8 '+str(saved)+'\r').encode())
                deadline = time.monotonic() + 10
                while process.poll() is None:
                    assert time.monotonic() < deadline, screen()
                    pump(.02)
                row[who] = {'initial': initial, 'moved': moved, 'resized': resized, 'redrawn': redrawn,
                            'saved': list(saved.read_bytes()),
                            'source': list(source.read_bytes()) if source.exists() else None,
                            'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before, 'raw': list(raw)}
                OUTPUT.with_name(OUTPUT.stem+'-partial.json').write_text(json.dumps({'previous':results,'current':row}))
                assert bytes(row[who]['saved']) == (b'' if original is None else original)
                assert row[who]['source'] == (None if original is None else list(original))
                assert row[who]['exit'] == 0 and row[who]['restored']
            except BaseException:
                OUTPUT.with_name(OUTPUT.stem+'-unexpected.json').write_text(json.dumps({'previous':results,'current':row,'raw':list(raw),'screen':screen()}))
                raise
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait()
                os.close(master)
                os.close(slave)
    row['differences'] = [key for key in ['initial', 'moved', 'resized', 'redrawn', 'saved', 'source', 'exit', 'restored']
                          if row['native'][key] != row['rust'][key]]
    results.append(row)
    OUTPUT.write_text(json.dumps(results))
    print(label, row['differences'], flush=True)
    if index == 14:
        assert len(results) == 15
        assert not any(row['differences'] for row in results)
assert len(CASES) == 24 and len(results) == 24
assert not any(row['differences'] for row in results)
print(f'Startup file report: {len(results)} Main/Native full-screen, cursor and independent saved-byte pairs matched', flush=True)
