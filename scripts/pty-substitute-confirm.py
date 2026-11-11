#!/usr/bin/env python3
"""実端末で確認待ちを観測し、回答・保存byte・端末復元を固定Vimへ照合する。"""
import errno
import fcntl
import hashlib
import json
import os
from pathlib import Path
import pty
import re
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time

vim = shutil.which('vim')
assert subprocess.check_output([vim, '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
binary = Path(os.environ.get('RV_CONFIRM_PTY_BIN', 'target/debug/rust-vim')).resolve()
screen_binary = Path(os.environ.get('RV_CONFIRM_PTY_SCREEN', 'target/debug/examples/command-screen')).resolve()
evidence = Path(os.environ.get('RV_CONFIRM_PTY_EVIDENCE', 'target/substitute-confirm-pty-evidence'))
evidence.mkdir(parents=True, exist_ok=True)
fixtures = [
    (b'xx\nxx\n', '%s/x/ZZ/gc', 'yyyy', '', b'ZZZZ\nZZZZ\n'),
    (b'xx\nxx\n', '%s/x/ZZ/gc', 'nnnn', '', b'xx\nxx\n'),
    (b'xx\nxx\n', '%s/x/ZZ/gc', 'a', 'u', b'xx\nxx\n'),
    (b'xx\nxx\n', '%s/x/ZZ/gc', 'yyyy', 'u', b'ZZZZ\nxx\n'),
    (b'xx\nxx\n', '%s/x/ZZ/gc', 'ynl', '', b'ZZx\nZZx\n'),
    (b'xx\nxx\n', '%s/x/ZZ/gc', 'yq', '', b'ZZx\nxx\n'),
    (b'xx\nxx\n', '%s/x/ZZ/gc', 'y\x1b', '', b'ZZx\nxx\n'),
    (b'xx\nxx\n', '%s/x/ZZ/gc', 'y\x03', '', b'xx\nxx\n'),
    (b'xx\nxx\n', '%s/x/ZZ/gc', '\x05\x19a', '', b'ZZZZ\nZZZZ\n'),
    (b'x x\nx\n', r'%s/x/A\rB/gc', 'a', '', b'A\nB A\nB\nA\nB\n'),
    (b'x\ny\nx\ny\n', r'%s/x\ny/Z/gc', 'a', '', b'Z\nZ\n'),
    (b'xx\ny\nxx\n', 'g/x/s/x/Z/gc', 'aa', 'u', b'ZZ\ny\nxx\n'),
    (b'xx\n', 's/x/Z/gc | normal! A!', 'yq', '', b'Zx!\n'),
    (b'A\xc1\x80B\n', r'%s/./[&]/gc', 'a', '', b'[A][@][B]\n'),
    (b'A\xc0\x8aB\n', r'%s/./[&]/gc', 'a', '', b'[A][\0][B]\n'),
    (b'A\xc0\x8dB\n', r'%s/./[&]/gc', 'a', '', b'[A][\n][B]\n'),
    (b'A\xc1\x81B\n', r'%s/\(.*\)/\L&/gc', 'a', '', b'aab\n'),
]
for value in range(128):
    pair = bytes([0xc0 | (value >> 6), 0x80 | (value & 63)])
    fixtures.append((b'A' + pair + b'B\n', r'%s/./[&]/gc', 'a', '', None))
observations = []
for index, (initial, command, answers, tail, expected) in enumerate(fixtures):
    results = []
    runs = []
    for native in [True, False]:
        with tempfile.TemporaryDirectory(prefix='rust-vim-confirm-pty-') as directory:
            root = Path(directory)
            source = root / 'input'
            source.write_bytes(initial)
            master, slave = pty.openpty()
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
            before = termios.tcgetattr(slave)
            args = [vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '--cmd',
                    'set fencs=utf-8,cp932,euc-jp,latin1', str(source)] if native else [str(binary), str(source)]
            process = subprocess.Popen(args, stdin=slave, stdout=slave, stderr=slave,
                env={**os.environ, 'TERM': 'xterm-256color', 'XDG_CONFIG_HOME': str(root)})
            data = bytearray()
            raw = bytearray()
            question_frames = []
            def receive():
                if select.select([master], [], [], .02)[0]:
                    try:
                        chunk = os.read(master, 65536)
                        data.extend(chunk)
                        raw.extend(chunk)
                    except OSError as error:
                        if error.errno != errno.EIO or process.poll() is None:
                            raise
            def frame():
                return json.loads(subprocess.check_output([str(screen_binary), '--full'], input=raw, timeout=10))
            def token(value):
                deadline = time.monotonic() + 10
                while True:
                    if value == b'(y/n/a/q/l/^E/^Y)':
                        # A diff may reuse existing cells; inspect the full terminal.
                        current = frame() if b'\x1b[?25h' in data else None
                        rows = [] if current is None else [''.join(row) for row in current['grid']]
                        matched = any(value.decode() in row for row in rows)
                        if matched:
                            question_frames.append({'raw_offset': len(raw), 'rows': rows, 'cursor': current['cursor']})
                    else:
                        matched = value in data or value in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', data)
                    if matched:
                        return
                    assert process.poll() is None and time.monotonic() < deadline, (index, native, data[-1200:])
                    receive()
            try:
                token(b'xx' if initial.startswith(b'xx') else b'x' if initial.startswith(b'x') else b'A')
                data.clear()
                os.write(master, (':' + command + '\r').encode())
                token(b'(y/n/a/q/l/^E/^Y)')
                assert process.poll() is None and source.read_bytes() == initial
                for position, key in enumerate(answers):
                    data.clear()
                    os.write(master, key.encode())
                    if position + 1 < len(answers) and (native or key not in "\x05\x19"):
                        token(b'(y/n/a/q/l/^E/^Y)' if native else b'\x1b[?25h')
                    else:
                        until = time.monotonic() + .1
                        while time.monotonic() < until:
                            receive()
                os.write(master, (tail + ':wq!\r').encode())
                deadline = time.monotonic() + 10
                while process.poll() is None:
                    assert time.monotonic() < deadline, (index, native, data[-1200:])
                    receive()
                assert process.wait() == 0, (index, native)
                saved = source.read_bytes()
                if expected is not None:
                    assert saved == expected, (index, native, saved, expected)
                assert termios.tcgetattr(slave) == before, (index, native, 'termios')
                results.append(list(saved))
                record = evidence / f'{index}-{"native" if native else "rust"}.json'
                record.write_text(json.dumps({'native': native, 'binary_sha256': hashlib.sha256(Path(vim if native else binary).read_bytes()).hexdigest(), 'raw': list(raw), 'question_frames': question_frames, 'saved': list(saved), 'terminal_restored': True}))
                runs.append(str(record.resolve()))
            except BaseException:
                (evidence / 'unexpected.json').write_text(json.dumps({'case': index, 'native': native, 'initial': list(initial), 'command': command, 'answers': answers, 'tail': tail, 'raw': list(raw), 'fragment': list(data), 'frame': frame(), 'exit': process.poll(), 'question_frames': question_frames, 'previous': observations}))
                raise
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait()
                os.close(master)
                os.close(slave)
    assert results[0] == results[1], (index, results)
    observations.append({'case': index, 'input': list(initial), 'command': command,
                         'answers': answers, 'tail': tail, 'native': results[0], 'rust': results[1], 'runs': runs})
    Path('target/substitute-confirm-pty-partial.json').write_text(json.dumps(observations, ensure_ascii=False, indent=2))
assert len(observations) == 145
Path('target/substitute-confirm-pty.json').write_text(json.dumps(observations, ensure_ascii=False, indent=2))
print('pty substitute confirmation: 145 saves matched; pending prompts and terminal restoration verified')
