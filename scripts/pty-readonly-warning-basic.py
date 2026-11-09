#!/usr/bin/env python3
"""W10のNormal基本経路を固定VimとMainの実端末で比較する。"""
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import resource
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time

vim = shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
binary = str(Path(os.environ.get('RV_BIN', 'target/debug/rust-vim')).resolve())
warning_text = b'W10: Warning: Changing a readonly file'
original = b'abcabc\nnext\n'
cases = [('delete', b'x'), ('insert-no-change', b'i\x1b'),
         ('undo-no-history', b'u'), ('yank', b'yy'),
         ('normal-bulk', b':normal! xxx\r'), ('mapped-bulk', b'Q')]
observations = []
output = Path('target/readonly-warning-basic-pty.json')
output.parent.mkdir(exist_ok=True)


def plain(raw):
    return re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw)


def observe(label, command, interrupted, native, signal_byte=b'\x03'):
    with tempfile.TemporaryDirectory(prefix='rust-vim-w10-') as directory:
        root = Path(directory)
        source, saved = root / 'source', root / 'saved'
        source.write_bytes(original)
        source.chmod(0o444)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        raw = bytearray()

        def own_terminal():
            resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        args = [vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else [binary]
        process = subprocess.Popen(args + [str(source)], stdin=slave, stdout=slave,
                                   stderr=slave, preexec_fn=own_terminal,
                                   env={**os.environ, 'TERM': 'xterm-256color'})

        def pump(duration):
            end = time.monotonic() + duration
            while time.monotonic() < end:
                if select.select([master], [], [], min(.01, max(0, end - time.monotonic())))[0]:
                    raw.extend(os.read(master, 65536))

        def wait(predicate):
            end = time.monotonic() + 10
            while not predicate():
                if process.poll() is not None:
                    assert predicate(), bytes(raw[-1500:])
                    return
                assert time.monotonic() < end, bytes(raw[-1500:])
                pump(.02)

        try:
            wait(lambda: b'abcabc' in plain(raw))
            if label == 'mapped-bulk':
                os.write(master, b':nnoremap Q xxx\r')
                pump(.1)
            offset = len(raw)
            start = time.monotonic()
            os.write(master, command)
            pump(.12)
            warning = warning_text in plain(raw[offset:])
            attributes = termios.tcgetattr(slave)
            isig = bool(attributes[3] & termios.ISIG)
            assert not attributes[3] & (termios.ICANON | termios.ECHO)
            assert warning == (label != 'yank'), (label, native, bytes(raw[-1500:]))
            assert isig == warning, (label, native, attributes)
            if warning and interrupted:
                os.write(master, signal_byte)
            if warning:
                wait(lambda: not (termios.tcgetattr(slave)[3] & termios.ISIG))
            resumed = time.monotonic() - start
            if warning:
                assert (resumed < .6 if interrupted else .8 < resumed < 2), resumed
            pump(.2)
            screens = []
            if label == 'delete':
                for payload in [b'', b'yy']:
                    if payload:
                        os.write(master, payload)
                        pump(.2)
                    screens.append(json.loads(subprocess.check_output(
                        ['target/debug/examples/command-screen'], input=bytes(raw), timeout=10)))
            os.write(master, b'\x1b')
            pump(.16)
            os.write(master, (':wq! ++enc=utf-8 ' + str(saved) + '\r').encode())
            wait(lambda: process.poll() is not None)
            row = {'native': native, 'label': label, 'command': list(command),
                   'interrupt': interrupted, 'signal': list(signal_byte), 'warning': warning, 'isig_120ms': isig,
                   'resumed_seconds': resumed, 'saved': list(saved.read_bytes()),
                   'source': list(source.read_bytes()), 'exit': process.wait(),
                   'restored': termios.tcgetattr(slave) == before, 'screens': screens, 'raw': list(raw)}
            assert row['exit'] == 0 and row['restored'] and source.read_bytes() == original
            return row
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


for label, command in cases:
    for interrupted in [False, True]:
        native = observe(label, command, interrupted, True)
        actual = observe(label, command, interrupted, False)
        row = {'native': native, 'rust': actual}
        observations.append(row)
        output.write_text(json.dumps({'vim_version': version, 'observations': observations}, indent=2))
        for field in ['warning', 'isig_120ms', 'saved', 'source', 'exit', 'restored', 'screens']:
            assert native[field] == actual[field], (label, interrupted, field, row)
        print(label, 'interrupted' if interrupted else 'complete', 'matched', flush=True)
native = observe('delete', b'x', True, True, signal_byte=b'\x1c')
actual = observe('delete', b'x', True, False, signal_byte=b'\x1c')
observations.append({'native': native, 'rust': actual})
output.write_text(json.dumps({'vim_version': version, 'observations': observations}, indent=2))
for field in ['warning', 'isig_120ms', 'saved', 'source', 'exit', 'restored', 'screens']:
    assert native[field] == actual[field], ('SIGQUIT', field, native, actual)
assert len(observations) == 13
print('Readonly warning basic: 13 Main/Native PTY pairs matched', flush=True)
