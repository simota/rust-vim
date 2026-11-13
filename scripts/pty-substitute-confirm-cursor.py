#!/usr/bin/env python3
"""確認取消直後の仮想行末を実Mainの全画面・保存・端末復元で比較する。"""
import errno
import fcntl
import json
import os
from pathlib import Path
import pty
import select
import struct
import subprocess
import tempfile
import termios
import time

binary = str(Path('target/debug/rust-vim').resolve())
screen = str(Path('target/debug/examples/command-screen').resolve())
output = Path(os.environ.get('RV_CONFIRM_CURSOR_OBSERVATIONS', 'target/substitute-confirm-cursor-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
observations = []
for name, answers, expected in [('quit', [b'q'], b'ab\nc\n'),
                                ('escape', [b'\x1b'], b'ab\nc\n'),
                                ('interrupt', [b'\x03'], b'ab\nc\n'),
                                ('yes-quit', [b'y', b'q'], b'ab-\nc\n')]:
    item = {'name': name, 'answers': [list(a) for a in answers]}
    observations.append(item)
    for label in ['native', 'rust']:
        with tempfile.TemporaryDirectory(prefix='rv-confirm-cursor-') as directory:
            root = Path(directory)
            source = root / 'body'
            source.write_bytes(b'ab\nc\n')
            config = root / 'init.vim'
            config.write_text('set t_zz=READY\n')
            args = (['vim', '--noplugin', '-N', '-n', '-i', 'NONE', '-u', str(config)]
                    if label == 'native' else [binary, '-u', str(config)]) + [str(source)]
            master, slave = pty.openpty()
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
            before = termios.tcgetattr(slave)
            process = subprocess.Popen(args, stdin=slave, stdout=slave, stderr=slave,
                                       env={**os.environ, 'TERM': 'xterm-256color'})
            raw = bytearray()
            def receive():
                if select.select([master], [], [], .02)[0]:
                    try:
                        raw.extend(os.read(master, 65536))
                    except OSError as error:
                        if error.errno != errno.EIO:
                            raise
            def frame():
                return json.loads(subprocess.check_output([screen, '--full'], input=bytes(raw)))
            def complete():
                return raw.rfind(b'\x1b[?25h') > raw.rfind(b'\x1b[?25l')
            def question():
                return '(y/n/a/q/l/^E/^Y)' in ''.join(frame()['grid'][-1])
            def wait(predicate):
                deadline = time.monotonic() + 10
                while not predicate():
                    if process.poll() is not None:
                        assert predicate(), (name, label, raw[-1200:])
                        return
                    assert time.monotonic() < deadline, (name, label, raw[-1200:])
                    receive()
            try:
                wait(lambda: ''.join(frame()['grid'][0]).startswith('ab') and complete())
                os.write(master, b':%s/$/-/gc\r')
                wait(lambda: question() and complete())
                item[label + '_question'] = frame()
                for answer in answers:
                    os.write(master, answer)
                    if answer == b'y':
                        wait(lambda: ''.join(frame()['grid'][0]).startswith('ab-') and question() and complete())
                    else:
                        wait(lambda: not question() and complete())
                item[label + '_after_answer'] = frame()
                os.write(master, b':set t_zz?\r')
                wait(lambda: 't_zz             READY' in ''.join(frame()['grid'][-1]) and complete())
                final = frame()
                os.write(master, b':wq\r')
                deadline = time.monotonic() + 10
                while process.poll() is None:
                    assert time.monotonic() < deadline, (name, label, 'exit')
                    receive()
                value = {'frame': final, 'saved': list(source.read_bytes()),
                         'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before,
                         'raw': list(raw)}
                item[label] = value
                assert value['exit'] == 0 and value['restored'] and bytes(value['saved']) == expected, (name, label, value)
            finally:
                if label not in item:
                    item[label] = {'incomplete': True, 'raw': list(raw), 'frame': frame(), 'exit': process.poll()}
                output.write_text(json.dumps(observations, ensure_ascii=False))
                if process.poll() is None:
                    process.kill()
                    process.wait()
                os.close(master)
                os.close(slave)
    assert item['native_after_answer'] == item['rust_after_answer'], (name, 'after-answer frame')
    assert item['native']['frame'] == item['rust']['frame'], (name, 'final frame')
    print(name, 'after-answer frame/cursor, saved bytes and TTY matched', flush=True)

assert len(observations) == 4
assert not [item['name'] for item in observations
            if item['native_question'] != item['rust_question']], 'initial question frame'
