#!/usr/bin/env python3
"""マッピングの実打鍵・待機・割込・保存と端末設定の復元をNativeへ照合する。"""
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

fixtures = [
    ('nmap Q xx', [(b'Q', 0)], b'cdef\n'),
    ('nmap Q l|nmap l x', [(b'Q', 0)], b'bcdef\n'),
    ('nnoremap Q l|nmap l x', [(b'Q', 0)], b'abcdef\n'),
    ('nmap QQ xx', [(b'QQ', 0)], b'cdef\n'),
    ('nmap Q x|nmap QQ 2x', [(b'Q', .16)], b'bcdef\n'),
    ('nmap lQ x', [(b'l', .16)], b'abcdef\n'),
    ('nmap lQ x', [(b'l', 0), (b'\x03', .16)], b'abcdef\n'),
    ('nmap Q xx', [(b'Qu', 0)], b'abcdef\n'),
    ('nmap <C-X> x', [(b'\x18', 0)], b'bcdef\n'),
    (r'nmap <C-\> x', [(b'\x1c', 0)], b'bcdef\n'),
    ('nmap <C-@> x', [(b'\0', 0)], b'bcdef\n'),
    ('nmap <C-8> x', [(b'\x18', 0)], b'abcdef\n'),
    ('nmap <M-a> x', [(b'\x1ba', 0)], b'bcdef\n'),
    ('imap Q Z', [(b'iQ', 0), (b'\x1b', .16)], b'Zabcdef\n'),
    ('cmap Q x', [(b':s/a/Q/\r', 0)], b'xbcdef\n'),
    ('nmap Q x', [(b':normal! Q\r', 0)], b'abcdef\n'),
    ('nmap Q x', [(b':normal Q\r', 0)], b'bcdef\n'),
    ('set notimeout|nmap lq x', [(b'l', .16), (b'q', 0)], b'bcdef\n'),
]


def run(index, setup, steps, native):
    with tempfile.TemporaryDirectory(prefix='rust-vim-mapping-pty-') as directory:
        source = Path(directory) / 'input'
        source.write_bytes(b'abcdef\n')
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        args = [shutil.which('vim'), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else ['target/debug/rust-vim']
        if native and any(b'\x1ba' in keys for keys, _ in steps):
            # ESC形式のAltを扱う端末設定をNativeへ明示する。
            args += ['-c', r'execute "set <M-a>=\ea"']
        process = subprocess.Popen([*args, str(source)], stdin=slave, stdout=slave, stderr=slave,
                                   env={**os.environ, 'TERM': 'xterm-256color'})
        output = bytearray()
        def pump(duration):
            deadline = time.monotonic() + duration
            while time.monotonic() < deadline:
                if select.select([master], [], [], min(.02, max(0, deadline-time.monotonic())))[0]:
                    output.extend(os.read(master, 65536))
        def send(keys):
            for byte in keys:
                os.write(master, bytes([byte]))
                pump(.01)
        try:
            ready = b'abcdef' if native else b'\x1b[1;6H\x1b[0mf'
            deadline = time.monotonic() + 10
            while ready not in output:
                assert process.poll() is None and time.monotonic() < deadline, (index, native, output[-1000:])
                pump(.02)
            send(b':set timeoutlen=80 ttimeout ttimeoutlen=20\r')
            send((':'+setup+'\r').encode())
            for keys, delay in steps:
                send(keys)
                pump(delay)
            send(b':wq\r')
            deadline = time.monotonic() + 10
            while process.poll() is None:
                assert time.monotonic() < deadline, (index, native, output[-1000:])
                pump(.02)
            assert process.wait() == 0, (index, native, output[-1000:])
            assert termios.tcgetattr(slave) == before, (index, native, '端末属性が復元されていない')
            return list(source.read_bytes())
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


if __name__ == '__main__':
    assert subprocess.check_output([shutil.which('vim'), '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
    observed = []
    failures = []
    path = Path(os.environ.get('RV_MAPPING_PTY_OBSERVATIONS', '/tmp/rust-vim-mapping-pty.json'))
    for index, (setup, steps, expected) in enumerate(fixtures):
        native = run(index, setup, steps, True)
        actual = run(index, setup, steps, False)
        item = {'case':index, 'setup':setup, 'steps':[(list(k), d) for k,d in steps],
                'expected':list(expected), 'native':native, 'rust':actual,
                'native_alt_termcode':any(b'\x1ba' in keys for keys, _ in steps)}
        observed.append(item)
        if native != actual or native != list(expected):
            failures.append(item)
        path.write_text(json.dumps({'observations':observed, 'failures':failures}, ensure_ascii=False, indent=2))
        print(index, len(fixtures), len(failures), flush=True)
    assert not failures, failures
    print('mapping pty: saved bytes and terminal restoration matched', len(observed))
