#!/usr/bin/env python3
"""起動時のW10を待つ間のEx継続と割り込みを固定Vimと比較する。"""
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
from itertools import product
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
parser = ROOT / 'target/debug/examples/command-wrap-screen'
vim = shutil.which('vim')
rust = str(Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve())
output = Path(os.environ.get('RV_STARTUP_WARNING_OBSERVATIONS', ROOT / 'target/startup-warning-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
assert subprocess.check_output([vim, '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
cases = []
binaries = (('native', vim), ('rust', rust))
configurations = (
    ('argument', b'', b's/^/Z/c', b'Z\n', b'Z\n'),
    ('explicit-edit', b'edit! source\n', b's/^/Z/c', b'Zabc\n', b'abc\n'),
    ('explicit-edit-split', b'edit! source\n', br's/^/Z\rY/c', b'Z\nYabc\n', b'Z\nabc\n'),
)
for (label, prefix, substitution, accepted, interrupted), separator, interrupt, (who, binary) in product(
    configurations, (b'\n', b' | '), (False, True), binaries,
):
    with tempfile.TemporaryDirectory(prefix="rv-confirm-signal-") as directory:
        path = Path(directory)
        (path / 'config').write_bytes(prefix + substitution + separator + b'write! following\n')
        (path / 'source').write_bytes(b'abc\nnext\nlast\nend\n')
        (path / 'source').chmod(0o444)
        argv = ([binary, '-Nu', 'config', '-N', '-n', '-i', 'NONE'] if who == 'native'
                else [binary, '-u', 'config', '-i', 'NONE'])
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        child = subprocess.Popen([*argv, 'source'], cwd=path, stdin=slave, stdout=slave, stderr=slave,
                                 env={**os.environ, 'HOME': directory, 'TERM': 'xterm-256color'})
        raw = bytearray()
        def wait_for(predicate):
            end = time.monotonic() + 10
            while not predicate():
                assert child.poll() is None and time.monotonic() < end, (who, interrupt, raw[-500:])
                if select.select([master], [], [], .02)[0]:
                    raw.extend(os.read(master, 65536))
        def screen():
            value = subprocess.check_output(
                [parser], input=json.dumps([list(raw), [[0, 24, 80]]]).encode(), timeout=10,
            )
            return [''.join(line).rstrip() for line in json.loads(value)['grid']]
        try:
            wait_for(lambda: any('^E/^Y)?' in line for line in screen()))
            os.write(master, b'y\r')
            wait_for(lambda: b'W10: Warning: Changing a readonly file' in raw
                     or any('W10: Warning: Changing a readonly file' in line for line in screen()))
            assert b'\x1b[?1049h' not in raw and termios.tcgetattr(slave)[3] & termios.ICANON, (
                who, label, interrupt, screen(),
            )
            header = b'Error detected while processing ' + os.fsencode(path / 'config') + b':'
            assert header in raw, (who, label, interrupt, screen())
            source_line = 2 if prefix else 1
            assert f'line {source_line:4}:'.encode() in raw, (who, label, interrupt, screen())
            row = {
                'side': who,
                'case': label,
                'separator': separator.decode(),
                'signal': interrupt,
                'following_at_warning': (path / 'following').is_file(),
            }
            if interrupt:
                child.send_signal(signal.SIGINT)
                wait_for(lambda: b'Interrupt: Press ENTER or type command to continue' in raw)
                # Vim may still be flushing typeahead from SIGINT after drawing the prompt.
                channel = Path(f'/proc/{child.pid}/wchan')
                wait_for(lambda: any(wait in channel.read_text() for wait in ('select', 'poll')))
                os.write(master, b'\r')
            wait_for(lambda: b'\x1b[?25h' in raw.partition(b'\x1b[?1049h')[2])
            row['following_after_warning'] = (path / 'following').is_file()
            row['interrupted_diagnostic'] = b'Interrupted' in raw
            row['raw'] = list(raw)
            os.write(master, b':wq! ++enc=utf-8 saved\r')
            assert child.wait(timeout=10) == 0
            assert termios.tcgetattr(slave) == before
            assert (path / 'source').read_bytes() == b'abc\nnext\nlast\nend\n'
            expected = (interrupted if interrupt else accepted) + b'next\nlast\nend\n'
            assert (path / 'saved').read_bytes() == expected
            if row['following_after_warning']:
                assert (path / 'following').read_bytes() == expected
            cases.append(row)
            output.write_text(json.dumps(cases))
            print({key: value for key, value in row.items() if key != 'raw'}, flush=True)
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)

assert len(cases) == 24
for row in cases:
    assert row['following_at_warning'] is False, row['side']
    assert row['following_after_warning'] == (not row['signal']), row['side']
    assert row['interrupted_diagnostic'] == row['signal'], row['side']
