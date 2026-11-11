#!/usr/bin/env python3
"""起動質問中の端末resizeと回答後の画面/保存/復元をNative/Main比較する。"""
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
import termios
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
VERSION = subprocess.check_output([VIM, '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
BINARY = str(Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve())
SCREEN = str(ROOT / 'target/debug/examples/command-wrap-screen')
OUTPUT = Path(os.environ.get('RV_STARTUP_RESIZE_OBSERVATIONS', ROOT / 'target/startup-resize-pty.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
CLOCK = OUTPUT.with_name(OUTPUT.stem + '-clock.so')
subprocess.run(['cc', '-Wall', '-Wextra', '-Werror', '-shared', '-fPIC', str(ROOT / 'scripts/support/startup-wall-clock.c'), '-ldl', '-o', str(CLOCK)], check=True)
subprocess.run(['python3', '-c', 'import time; assert time.time() == 1000; before = time.monotonic(); time.sleep(.02); assert time.monotonic() - before >= .02'], env={**os.environ, 'LD_PRELOAD': str(CLOCK)}, check=True)
TEXT = b'abc\nnext\nlast\nend\n'
CASES = [
    ('empty-shrink', b's/^/Z/c\n', b'y', b'Z\nnext\nlast\nend\n', [(12, 40)]),
    ('empty-grow', b's/^/Z/c\n', b'y', b'Z\nnext\nlast\nend\n', [(30, 100)]),
    ('io-shrink', b'edit! @SOURCE@\ns/^/Z/c\n', b'y', b'Zabc\nnext\nlast\nend\n', [(12, 40)]),
    ('io-grow', b'edit! @SOURCE@\ns/^/Z/c\n', b'y', b'Zabc\nnext\nlast\nend\n', [(30, 100)]),
]
for prefix, config, expected in [('empty', b's/^/Z/c\n', b'Z\nnext\nlast\nend\n'), ('io', b'edit! @SOURCE@\ns/^/Z/c\n', b'Zabc\nnext\nlast\nend\n')]:
    for label, plan in [('cycle-grow', [(12, 40), (30, 100)]), ('cycle-restore', [(12, 40), (24, 80)])]:
        CASES.append((prefix+'-'+label, config, b'y', expected, plan))
observations = []
for label, config, answer, expected, plan in CASES:
    row = {'label': label, 'config': list(config), 'answer': list(answer), 'expected': list(expected)}
    for who, binary, native in [('native', VIM, True), ('rust', BINARY, False)]:
        with tempfile.TemporaryDirectory(prefix='rv-startup-confirm-pty-') as directory:
            root = Path(directory)
            source, rc, saved = root / 'source', root / 'init.vim', root / 'saved'
            source.write_bytes(TEXT)
            rc.write_bytes(config.replace(b'@SOURCE@', str(source).encode()))
            master, slave = pty.openpty()
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
            before = termios.tcgetattr(slave)
            args = [binary, '-Nu', str(rc), '-N', '-n', '-i', 'NONE'] if native else [binary, '-u', str(rc)]
            process = subprocess.Popen(args + [str(source)], stdin=slave, stdout=slave, stderr=slave, env={**os.environ, 'HOME': directory, 'TERM': 'xterm-256color', 'LD_PRELOAD': str(CLOCK)})
            raw, events = bytearray(), []
            sizes = [[0, 24, 80]]
            def pump(seconds):
                end = time.monotonic() + seconds
                while time.monotonic() < end:
                    if select.select([master], [], [], min(.01, max(0, end-time.monotonic())))[0]:
                        raw.extend(os.read(master, 65536))
            def screen():
                data = json.loads(subprocess.check_output([SCREEN], input=json.dumps([list(raw), sizes]).encode(), timeout=10))
                return {'cursor': data['cursor'], 'rows': [''.join(line).rstrip().replace(directory, '<root>') for line in data['grid']]}
            def question(frame):
                return any('^E/^Y)?' in line for line in frame['rows'])
            try:
                deadline = time.monotonic() + 10
                while not question(screen()):
                    assert time.monotonic() < deadline, (label, who, screen())
                    pump(.02)
                pump(.15)
                initial = screen()
                flags = termios.tcgetattr(slave)[3]
                canonical, echo = bool(flags & termios.ICANON), bool(flags & termios.ECHO)
                resize_frames = []
                for new_rows, new_cols in plan:
                    sizes.append([len(raw), new_rows, new_cols])
                    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', new_rows, new_cols, 0, 0))
                    os.kill(process.pid, signal.SIGWINCH)
                    events.append({'resize': [new_rows, new_cols], 'raw_size': len(raw)})
                    pump(.3)
                    resize_frames.append(screen())
                after_resize = resize_frames[-1]
                events.append({'input': list(answer), 'raw_size': len(raw), 'lflag': flags})
                os.write(master, answer)
                pump(.15)
                before_enter = screen()
                events.append({'input': [13], 'raw_size': len(raw)})
                os.write(master, b'\r')
                pump(.3)
                before_acknowledgement = screen()
                acknowledgements = []
                deadline = time.monotonic() + 10
                while any('Press ENTER' in line for line in screen()['rows']):
                    assert time.monotonic() < deadline, (label, who, screen())
                    os.write(master, b'\r')
                    pump(.15)
                    acknowledgements.append(screen())
                ready = screen()
                os.write(master, (':wq! ++enc=utf-8 ' + str(saved) + '\r').encode())
                deadline = time.monotonic() + 10
                while process.poll() is None:
                    assert time.monotonic() < deadline, (label, who, screen())
                    pump(.02)
                row[who] = {'initial': initial, 'after_resize': after_resize, 'resize_frames': resize_frames, 'sizes': sizes, 'before_enter': before_enter, 'canonical': canonical, 'echo': echo, 'question_before_enter': question(before_enter), 'ready': ready, 'before_acknowledgement': before_acknowledgement, 'acknowledgements': acknowledgements, 'saved': list(saved.read_bytes()), 'source': list(source.read_bytes()), 'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before, 'events': events, 'raw': list(raw), 'binary_sha256': hashlib.sha256(Path(binary).read_bytes()).hexdigest()}
                OUTPUT.with_name(OUTPUT.stem + '-partial.json').write_text(json.dumps({'previous': observations, 'current': row}))
                assert row[who]['exit'] == 0 and row[who]['restored']
                assert bytes(row[who]['source']) == TEXT
                assert bytes(row[who]['saved']) == expected
                if native:
                    assert canonical and echo
            except BaseException:
                OUTPUT.with_name(OUTPUT.stem + '-unexpected.json').write_text(json.dumps({'previous': observations, 'current': row, 'who': who, 'events': events, 'raw': list(raw), 'screen': screen()}))
                raise
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait()
                os.close(master)
                os.close(slave)
    row['differences'] = [key for key in ['initial', 'after_resize', 'resize_frames', 'before_enter', 'canonical', 'echo', 'question_before_enter', 'ready', 'before_acknowledgement', 'acknowledgements', 'saved', 'source', 'exit', 'restored'] if row['native'][key] != row['rust'][key]]
    observations.append(row)
    OUTPUT.write_text(json.dumps({'vim_version': VERSION, 'clock_sha256': hashlib.sha256(CLOCK.read_bytes()).hexdigest(), 'observations': observations}))
    print(label, row['differences'], flush=True)
assert len(observations) == 8
assert not any(row['differences'] for row in observations)
print('Startup confirmations: 8 resize Native/Main comparisons passed', flush=True)
