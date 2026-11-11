#!/usr/bin/env python3
"""EOF後のraw ACK単独キー・未完UTF8・後続入力の引継ぎを比較する。"""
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
OUTPUT = Path(os.environ.get('RV_STARTUP_ACK_KEY_OBSERVATIONS', ROOT / 'target/startup-ack-key-pty.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
CLOCK = OUTPUT.with_name(OUTPUT.stem + '-clock.so')
subprocess.run(['cc', '-Wall', '-Wextra', '-Werror', '-shared', '-fPIC', str(ROOT / 'scripts/support/startup-wall-clock.c'), '-ldl', '-o', str(CLOCK)], check=True)
subprocess.run(['python3', '-c', 'import time; assert time.time() == 1000; before = time.monotonic(); time.sleep(.02); assert time.monotonic() - before >= .02'], env={**os.environ, 'LD_PRELOAD': str(CLOCK)}, check=True)
TEXT = b'abc\nnext\nlast\nend\n'
BASE = b'edit! @SOURCE@\ns/^/Z/c\n'
CASES = [
    ('delete', BASE, [b'x'], b'\r', TEXT),
    ('space', BASE, [b' '], b'\r', b'Zabc\nnext\nlast\nend\n'),
    ('escape', BASE, [b'\x1b'], b'\r', b'Zabc\nnext\nlast\nend\n'),
    ('colon', BASE, [b':'], b'normal! iQ\r', b'QZabc\nnext\nlast\nend\n'),
    ('unicode-split', 'nmap 界 iQ<Esc>\n'.encode()+BASE, [b'\xe7', b'\x95\x8c'], b'\r', b'QZabc\nnext\nlast\nend\n'),
    ('ignored-up', BASE, [b'k'], b'\r', b'Zabc\nnext\nlast\nend\n'),
    ('ctrl-c', BASE, [b'\x03'], b'\r', b'Zabc\nnext\nlast\nend\n'),
]
CASES += [
    ('burst-delete-motion', BASE, [b'xj'], b'\r', TEXT),
    ('burst-command', BASE, [b':normal! iQ\r'], b'\r', b'QZabc\nnext\nlast\nend\n'),
    ('burst-unicode-motion', 'nmap 界 iQ<Esc>\n'.encode()+BASE, ['界j'.encode()], b'\r', b'QZabc\nnext\nlast\nend\n'),
    ('raw-ctrl-d', BASE, [b'\x04'], b'\r', b'Zabc\nnext\nlast\nend\n'),
]
observations = []
for label, config, parts, continuation, expected in CASES:
    answer = b'y'
    row = {'label': label, 'config': list(config), 'answer': list(answer), 'expected': list(expected)}
    for who, binary, native in [('native', VIM, True), ('rust', BINARY, False)]:
        with tempfile.TemporaryDirectory(prefix='rv-startup-confirm-pty-') as directory:
            root = Path(directory)
            source, rc, saved = root / 'source', root / 'init.vim', root / 'saved'
            if not label.startswith('missing-'):
                source.write_bytes(TEXT)
            rc.write_bytes(config.replace(b'@SOURCE@', str(source).encode()))
            master, slave = pty.openpty()
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
            before = termios.tcgetattr(slave)
            args = [binary, '-Nu', str(rc), '-N', '-n', '-i', 'NONE'] if native else [binary, '-u', str(rc)]
            process = subprocess.Popen(args + [str(source)], stdin=slave, stdout=slave, stderr=slave, env={**os.environ, 'HOME': directory, 'TERM': 'xterm-256color', 'LD_PRELOAD': str(CLOCK)})
            raw, events = bytearray(), []
            def pump(seconds):
                end = time.monotonic() + seconds
                while time.monotonic() < end:
                    if select.select([master], [], [], min(.01, max(0, end-time.monotonic())))[0]:
                        raw.extend(os.read(master, 65536))
            def screen():
                data = json.loads(subprocess.check_output([SCREEN], input=json.dumps([list(raw), [[0, 24, 80]]]).encode(), timeout=10))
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
                if answer:
                    os.write(master, answer)
                pump(.15)
                before_enter = screen()
                eof = termios.tcgetattr(slave)[6][termios.VEOF]
                assert eof == b'\x04'
                events.append({'input': list(answer), 'then_eof': list(eof), 'raw_size': len(raw)})
                for index in range(3 if 'repeated-empty' in label else 1):
                    os.write(master, eof)
                    pump(.15)
                pump(.15)
                after_eof_flags = termios.tcgetattr(slave)[3]
                after_eof = {'screen': screen(), 'exit': process.poll(), 'canonical': bool(after_eof_flags & termios.ICANON), 'echo': bool(after_eof_flags & termios.ECHO)}
                ack_frames = []
                for part in parts:
                    events.append({'ack_key': list(part), 'raw_size': len(raw)})
                    os.write(master, part)
                    pump(.3)
                    ack_frames.append(screen())
                events.append({'continuation': list(continuation), 'raw_size': len(raw)})
                os.write(master, continuation)
                pump(.3)
                before_acknowledgement = screen()
                acknowledgements = []
                deadline = time.monotonic() + 10
                while process.poll() is None and any('Press ENTER' in line for line in screen()['rows']):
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
                row[who] = {'initial': initial, 'ack_frames': ack_frames, 'after_eof': after_eof, 'before_enter': before_enter, 'canonical': canonical, 'echo': echo, 'question_before_enter': question(before_enter), 'ready': ready, 'before_acknowledgement': before_acknowledgement, 'acknowledgements': acknowledgements, 'saved': list(saved.read_bytes()) if saved.is_file() else None, 'source': list(source.read_bytes()) if source.is_file() else None, 'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before, 'events': events, 'raw': list(raw), 'binary_sha256': hashlib.sha256(Path(binary).read_bytes()).hexdigest()}
                OUTPUT.with_name(OUTPUT.stem + '-partial.json').write_text(json.dumps({'previous': observations, 'current': row}))
                assert row[who]['source'] == (None if label.startswith('missing-') else list(TEXT))
                if native:
                    assert canonical and echo and question(before_enter)
                    assert row[who]['exit'] == 0 and row[who]['restored']
                    assert bytes(row[who]['saved']) == expected
            except BaseException:
                OUTPUT.with_name(OUTPUT.stem + '-unexpected.json').write_text(json.dumps({'previous': observations, 'current': row, 'who': who, 'events': events, 'raw': list(raw), 'screen': screen()}))
                raise
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait()
                os.close(master)
                os.close(slave)
    row['differences'] = [key for key in ['initial', 'ack_frames', 'after_eof', 'before_enter', 'canonical', 'echo', 'question_before_enter', 'ready', 'before_acknowledgement', 'acknowledgements', 'saved', 'source', 'exit', 'restored'] if row['native'][key] != row['rust'][key]]
    observations.append(row)
    OUTPUT.write_text(json.dumps({'vim_version': VERSION, 'clock_sha256': hashlib.sha256(CLOCK.read_bytes()).hexdigest(), 'observations': observations}))
    print(label, row['differences'], flush=True)
assert len(observations) == 11
assert not any(row['differences'] for row in observations)
print('Startup confirmations: 11 ACK-key Native/Main comparisons passed', flush=True)
