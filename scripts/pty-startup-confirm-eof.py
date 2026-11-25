#!/usr/bin/env python3
"""起動確認中の空VEOF/回答VEOFと継続をNative/Main比較する。"""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import pty
import re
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
OUTPUT = Path(os.environ.get('RV_STARTUP_EOF_OBSERVATIONS', ROOT / 'target/startup-eof-pty.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
CLOCK = OUTPUT.with_name(OUTPUT.stem + '-clock.so')
subprocess.run(['cc', '-Wall', '-Wextra', '-Werror', '-shared', '-fPIC', str(ROOT / 'scripts/support/startup-wall-clock.c'), '-ldl', '-o', str(CLOCK)], check=True)
subprocess.run(['python3', '-c', 'import time; assert time.time() == 1000; before = time.monotonic(); time.sleep(.02); assert time.monotonic() - before >= .02'], env={**os.environ, 'LD_PRELOAD': str(CLOCK)}, check=True)
TEXT = b'abc\nnext\nlast\nend\n'
CASES = [
    ('empty-eof', b's/^/Z/c\n', b'', b'y\r', b'Z\nnext\nlast\nend\n'),
    ('answer-eof', b's/^/Z/c\n', b'y', b'\r', b'Z\nnext\nlast\nend\n'),
    ('io-empty-eof', b'edit! @SOURCE@\ns/^/Z/c\n', b'', b'y\r', b'Zabc\nnext\nlast\nend\n'),
    ('io-answer-eof', b'edit! @SOURCE@\ns/^/Z/c\n', b'y', b'\r', b'Zabc\nnext\nlast\nend\n'),
]
for prefix, config, accepted in [('empty', b's/^/Z/c\n', b'Z\nnext\nlast\nend\n'), ('io', b'edit! @SOURCE@\ns/^/Z/c\n', b'Zabc\nnext\nlast\nend\n')]:
    for answer in [b'n', b'q', b'a', b'l']:
        CASES.append((prefix+'-'+answer.decode()+'-eof', config, answer, b'\r', TEXT if answer in [b'n', b'q'] else accepted))
    CASES.append((prefix+'-repeated-empty-eof', config, b'', b'y\r', accepted))
CASES += [
    ('missing-empty-eof', b's/^/Z/c\n', b'', b'y\r', b'Z\n'),
    ('missing-answer-eof', b's/^/Z/c\n', b'y', b'\r', b'Z\n'),
]
PRINT_CASES = {}
for count in (1, 1025):
    printed = b'Z' * count
    for order in ('before', 'after'):
        label = f'print-{order}-{count}-answer-eof'
        if order == 'before':
            config = b's/^/' + printed + b'/p\n2s/^/Y/c\n'
            expected = printed + b'\nYnext\nlast\nend\n'
        else:
            config = b's/^/' + printed + b'/cp\n'
            expected = printed + b'\nnext\nlast\nend\n'
        CASES.append((label, config, b'y', b'\r', expected))
        PRINT_CASES[label] = (order, count)
READONLY_CASES = {
    'readonly-answer-eof': b's/^/Z/c\n',
    'readonly-write-eof': b's/^/Z/c\nwrite\n',
}
CASES += [(label, config, b'y', b'\r', b'Z\nnext\nlast\nend\n')
          for label, config in READONLY_CASES.items()]
observations = []
for label, config, answer, continuation, expected in CASES:
    row = {'label': label, 'config': list(config), 'answer': list(answer), 'expected': list(expected)}
    for who, binary, native in [('native', VIM, True), ('rust', BINARY, False)]:
        with tempfile.TemporaryDirectory(prefix='rv-startup-confirm-pty-') as directory:
            root = Path(directory)
            source, rc, saved = root / 'source', root / 'init.vim', root / 'saved'
            if not label.startswith('missing-'):
                source.write_bytes(TEXT)
            if label in READONLY_CASES:
                source.chmod(0o444)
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
                if label in PRINT_CASES:
                    return any('with ' in line for line in frame['rows'])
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
                if label in PRINT_CASES:
                    deadline = time.monotonic() + 10
                    while (termios.tcgetattr(slave)[3] & (termios.ICANON | termios.ECHO)
                           or not any('Press ENTER' in line for line in screen()['rows'])):
                        assert time.monotonic() < deadline, (label, who, screen())
                        pump(.02)
                after_eof_flags = termios.tcgetattr(slave)[3]
                after_eof = {'screen': screen(), 'exit': process.poll(), 'canonical': bool(after_eof_flags & termios.ICANON), 'echo': bool(after_eof_flags & termios.ECHO)}
                events.append({'continuation': list(continuation), 'raw_size': len(raw)})
                os.write(master, continuation)
                pump(.3)
                first_line = expected.splitlines()[0].decode()
                deadline = time.monotonic() + 10
                while True:
                    before_acknowledgement = screen()
                    if any('Press ENTER' in line for line in before_acknowledgement['rows']):
                        break
                    if (label in PRINT_CASES
                            and b'\x1b[?25h' in raw.partition(b'\x1b[?1049h')[2]):
                        break
                    if (before_acknowledgement['rows'][0] == first_line
                            and not termios.tcgetattr(slave)[3] & (termios.ICANON | termios.ECHO)):
                        break
                    assert process.poll() is None and time.monotonic() < deadline, (
                        label, who, before_acknowledgement)
                    pump(.02)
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
                if label in PRINT_CASES:
                    pump(.05)
                    order, count = PRINT_CASES[label]
                    before_eof = events[0]['raw_size']
                    after_eof_bytes = bytes(raw[before_eof:events[1]['raw_size']])
                    assert b'Press ENTER or type command to continue' in after_eof_bytes, (label, who)
                    assert b'\x1b[?1049h' not in raw[:events[1]['raw_size']], (label, who)
                    assert not after_eof['canonical'] and not after_eof['echo'] and not acknowledgements, (label, who)
                    flushed = count - 1
                    if order == 'before':
                        prefix, question_bytes, _ = bytes(raw[:before_eof]).partition(b'replace with Y (y/n/a/q/l/^E/^Y)?')
                        assert question_bytes and prefix.count(b'Z') == flushed, (label, who)
                        assert b'Z' not in after_eof_bytes, (label, who)
                    else:
                        assert after_eof_bytes.count(b'Z') == flushed, (label, who)
                    output = bytes(raw).rpartition(b'\x1b[?1049l')[2]
                    output = re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', output)
                    assert output.lstrip(b'\r\n') == b'Z', (label, who, output)
                if label in READONLY_CASES:
                    during_warning = bytes(raw[events[0]['raw_size']:events[1]['raw_size']])
                    assert b'W10: Warning: Changing a readonly file' in during_warning, (label, who)
                    assert b'Press ENTER' not in during_warning and b'E45:' not in during_warning, (label, who)
                    assert after_eof['canonical'] and after_eof['echo'], (label, who)
                row[who] = {'initial': initial, 'after_eof': after_eof, 'before_enter': before_enter, 'canonical': canonical, 'echo': echo, 'question_before_enter': question(before_enter), 'ready': ready, 'before_acknowledgement': before_acknowledgement, 'acknowledgements': acknowledgements, 'saved': list(saved.read_bytes()) if saved.is_file() else None, 'source': list(source.read_bytes()) if source.is_file() else None, 'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before, 'events': events, 'raw': list(raw), 'binary_sha256': hashlib.sha256(Path(binary).read_bytes()).hexdigest()}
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
    row['differences'] = [key for key in ['initial', 'after_eof', 'before_enter', 'canonical', 'echo', 'question_before_enter', 'ready', 'before_acknowledgement', 'acknowledgements', 'saved', 'source', 'exit', 'restored'] if row['native'][key] != row['rust'][key]]
    observations.append(row)
    OUTPUT.write_text(json.dumps({'vim_version': VERSION, 'clock_sha256': hashlib.sha256(CLOCK.read_bytes()).hexdigest(), 'observations': observations}))
    print(label, row['differences'], flush=True)
assert len(observations) == 16 + len(PRINT_CASES) + len(READONLY_CASES)
assert not any(row['differences'] for row in observations)
print(f'Startup confirmations: {len(observations)} EOF Native/Main comparisons passed', flush=True)
