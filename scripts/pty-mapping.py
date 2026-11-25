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
    ('nmap ab 2x|nmap <nowait> a x', [(b'ab', 0)], b'bcdef\n'),
    ('nmap <nowait> a x|nmap ab 2x', [(b'ab', 0)], b'cdef\n'),
    ('nmap a x|nmap ab 2x|nmap <nowait> a x', [(b'ab', 0)], b'cdef\n'),
    ('map a x|nmap ab 2x|nmap <nowait> a x', [(b'ab', 0)], b'bcdef\n'),
    ('nmap ab 2x|nmap <buffer> a x', [(b'ab', 0)], b'cdef\n'),
    ('nmap ab 2x|nmap <buffer> <nowait> a x', [(b'ab', 0)], b'bcdef\n'),
    ('nmap Q l|nmap <buffer> Q x', [(b'Q', 0)], b'bcdef\n'),
    ('nmap Q x|nmap <buffer> Q l|nmapclear', [(b'Q', 0)], b'abcdef\n'),
    ('nmap Q x|nmap <buffer> Q l|nmapclear <buffer>', [(b'Q', 0)], b'bcdef\n'),
    ('nmap <unique> Q x|nmap <unique> Q l', [(b'\x03Q', 0)], b'bcdef\n'),
    ('nmap <special> Q x', [(b'Q', 0)], b'bcdef\n'),
    ('map! Q Y|map! <buffer> Q Z', [(b'iQ', 0), (b'\x1b', .16)], b'Zabcdef\n'),
    ('nmap l x|nnoremap <buffer> Q l', [(b'Q', 0)], b'abcdef\n'),
    ('nmap <silent> Q x', [(b'Q', 0)], b'bcdef\n'),
    ('nmap W x|nmap <silent> Q W', [(b'Q', 0)], b'bcdef\n'),
    ('nmap <silent> Q :s/a/Z/<CR>', [(b'Q', 0)], b'Zbcdef\n'),
    ('nmap <silent> Q :s/a/Z/<CR>', [(b'Qu', 0)], b'abcdef\n'),
    ('imap <silent> Q Z', [(b'iQ', 0), (b'\x1b', .16)], b'Zabcdef\n'),
    ('cmap <silent> Q Z', [(b':s/a/Q/\r', 0)], b'Zbcdef\n'),
    ('set is|nmap <silent> Q /cde', [(b'Q', .06), (b'\r', 0), (b'x', 0)], b'abdef\n'),
    ('set is|nmap <silent> Q /cde', [(b'Q', .06), (b'\x03', .16)], b'abcdef\n'),
    ('set is|nmap <silent> Q /cde', [(b'Q', .06), (b'\x1b', .16)], b'abcdef\n'),

    ('nmap Q x', [(b'i\x1ba', 0), (b'\x1b', .16)], 'áabcdef\n'.encode()),

    ('nmap Q x', [(b'qai\x1bxQ', 0), (b'\x1b', .16), (b'q@a', 0)], 'øøQQabcdef\n'.encode()),
    ('nmap Q x', [(b'qaiX\x1bxQ', 0), (b'\x1b', .16), (b'q@a', 0)], 'XøXøQQabcdef\n'.encode()),
    ('cmap Q Z', [(b':s/a/\x1ba/\r', 0)], 'ábcdef\n'.encode()),

    ('nmap Q x', [(b'i\x1b\r', 0), (b'\x1b', .16)], '\u008dabcdef\n'.encode()),
    ('nmap Q x', [(b'i\x1b\x7f', 0), (b'\x1b', .16)], 'ÿabcdef\n'.encode()),
    ('nmap Q x', [(b'i\x1b\t', 0), (b'\x1b', .16)], '\u0089abcdef\n'.encode()),

    ('nmap #1 xx', [(b'\x1bOP', 0)], b'cdef\n'),
    ('nmap #0 xx', [(b'\x1b[21~', 0)], b'cdef\n'),
    ('nmap #1Q xx', [(b'\x1bOPQ', 0)], b'cdef\n'),
    ('nmap <F1> xx|nunmap #1|nmap <F1> x', [(b'\x1bOP', 0)], b'bcdef\n'),
    ('nmap <Leader>Q xx', [(b'\\Q', 0)], b'cdef\n'),
    ('imap <LocalLeader>Q Z', [(b'i\\Q', 0), (b'\x1b', .16)], b'Zabcdef\n'),
    ('set t_zz=LL|nmap <t_zz> xx|nmap Q LL', [(b'Q', 0)], b'cdef\n'),
    ('nmap LL x|set t_zz=LL|nmap <t_zz> xx|set cpo+=k|nmap Q LL', [(b'Q', 0)], b'bcdef\n'),
    ('set t_zz=LL|nmap <t_zz> xx|set cpo+=k|nmap Q <t_zz>', [(b'Q', 0)], b'cdef\n'),
]


def run(index, setup, steps, native):
    with tempfile.TemporaryDirectory(prefix='rust-vim-mapping-pty-') as directory:
        source = Path(directory) / 'input'
        source.write_bytes(b'abcdef\n')
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        args = [shutil.which('vim'), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else [os.environ.get('RV_BIN', 'target/debug/rust-vim')]
        if native:
            # ESC形式のAltを扱う端末設定をNativeへ明示する。
            for name, key, quoted in [('a', b'a', 'a'), ('x', b'x', 'x'), ('CR', b'\r', r'\r'), ('Char-127', b'\x7f', r'\x7f'), ('Tab', b'\t', r'\t')]:
                if any(b'\x1b'+key in keys for keys, _ in steps):
                    if name == 'Tab':
                        # KS_KEY=242とMeta-Tab=137を端末コードAPIへ直接渡す。
                        args += ['-c', r'call setbufvar(bufnr("%"), "&t_\xf2\x89", "\e\t")']
                    else:
                        args += ['-c', 'execute "set <M-'+name+'>=\\e'+quoted+'"']
        else:
            # Native's explicit Alt protocol is also given to the production Root loop.
            codes = [([242, key | 128], [27, key]) for key in (97, 120, 13, 127, 9)
                     if any(bytes([27, key]) in keys for keys, _ in steps)]
            if codes:
                protocol = Path(directory) / 'terminal-codes.json'
                protocol.write_text(json.dumps(codes))
                args = ['target/debug/examples/terminal-app-driver', str(protocol)]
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
            decoder = Path(__file__).resolve().parents[1] / 'target/debug/examples/command-screen'
            deadline = time.monotonic() + 10
            while True:
                if output:
                    screen = json.loads(subprocess.check_output([str(decoder), '--full'], input=bytes(output), timeout=5))
                    if ''.join(screen['grid'][0]).startswith('abcdef'):
                        break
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
                'native_alt_termcode':any(b'\x1b'+char in keys for char in [b'a',b'x',b'\r',b'\x7f',b'\t'] for keys, _ in steps)}
        observed.append(item)
        if native != actual or native != list(expected):
            failures.append(item)
        path.write_text(json.dumps({'observations':observed, 'failures':failures}, ensure_ascii=False, indent=2))
        print(index, len(fixtures), len(failures), flush=True)
    assert not failures, failures
    print('mapping pty: saved bytes and terminal restoration matched', len(observed))
