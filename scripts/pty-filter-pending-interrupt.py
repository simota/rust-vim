#!/usr/bin/env python3
"""短いfilter入力の後へ残ったCtrl-CとW10/報告の順序を比較する。"""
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

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
VERSION = subprocess.check_output([VIM, '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
BINARY = str(Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve())
SCREEN = str(ROOT / 'target/debug/examples/command-screen')
INTERRUPTS = [b'\x03', b'\x1b[27;5;99~', b'\x1b[27;5;67~', b'\x1b[99;5u', b'\x1b[67;5u']
_shim = tempfile.TemporaryDirectory(prefix='rv-filter-input-slow-shim-')
LIBRARY = Path(_shim.name) / 'slow.so'
subprocess.run(['cc', '-shared', '-fPIC', '-Wall', '-Wextra', '-Werror',
                str(ROOT / 'crates/rust-vim/tests/support/filter_input_slow.c'),
                '-ldl', '-o', str(LIBRARY)], check=True)


def plain(raw):
    return re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw)


def observe(readonly, interrupt, native, count=3):
    original = b"abcdef\nnext\nlast\nend\n".splitlines(keepends=True)
    original = b"".join(original[:count])
    with tempfile.TemporaryDirectory(prefix='rv-filter-slow-') as directory:
        root = Path(directory)
        source, saved, child, trace = [root / name for name in ['source', 'saved', 'child', 'trace']]
        release = root / 'release'
        source.write_bytes(original)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        raw = bytearray()

        def own_terminal():
            resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        args = [VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '--cmd',
                "let g:tmp=tempname() | let $RV_TEST_NATIVE_FILTER_DIR=fnamemodify(g:tmp, ':h') | let $RV_TEST_NATIVE_FILTER_PID=getpid()"] if native else [BINARY]
        process = subprocess.Popen(args + [str(source)], stdin=slave, stdout=slave,
                                   stderr=slave, preexec_fn=own_terminal,
                                   env={**os.environ, 'TERM': 'xterm-256color',
                                        'LD_PRELOAD': str(LIBRARY),
                                        'RV_TEST_INPUT_SLOW_TRACE': str(trace),
                                        'RV_TEST_INPUT_SLOW_RELEASE': str(release)})

        def pump(duration):
            end = time.monotonic() + duration
            while time.monotonic() < end:
                if select.select([master], [], [], min(.01, max(0, end - time.monotonic())))[0]:
                    raw.extend(os.read(master, 65536))

        def wait(predicate):
            end = time.monotonic() + 10
            while not predicate():
                if process.poll() is not None:
                    assert predicate(), (native, process.returncode, bytes(raw[-1500:]))
                    return
                assert time.monotonic() < end, (native, bytes(raw[-1500:]))
                pump(.02)

        def screen():
            full = json.loads(subprocess.check_output([SCREEN, '--full'], input=bytes(raw), timeout=10))
            return {'cursor': full['cursor'],
                    'rows': [''.join(row).rstrip().replace(directory, '<root>') for row in full['grid']]}

        try:
            wait(lambda: b'abcdef' in plain(raw) and not termios.tcgetattr(slave)[3] & termios.ISIG)
            os.write(master, b':set ro\r' if readonly else b':set noro\r')
            pump(.15)
            offset = len(raw)
            os.write(master, (':%!cat; touch ' + str(child) + '\r').encode())
            wait(lambda: trace.exists() and trace.read_text().startswith('entered\t') and trace.read_text().endswith('\n'))
            assert not child.exists(), (native, readonly, interrupt, count)
            during_isig = bool(termios.tcgetattr(slave)[3] & termios.ISIG)
            start = time.monotonic()
            if interrupt:
                written = os.write(master, interrupt)
                assert written == len(interrupt)
            release.touch()
            pump(2.5)
            wait(lambda: child.exists()
                 and not termios.tcgetattr(slave)[3] & termios.ISIG
                 and (count <= 2 or f'{count} lines filtered' in screen()['rows']))
            pump(.15)
            post = screen()
            child_started = child.exists()
            if 'Press ENTER' in post['rows'][-1]:
                os.write(master, b'\r')
                pump(.2)
            acknowledged = screen()
            os.write(master, (':wq! ' + str(saved) + '\r').encode())
            wait(lambda: process.poll() is not None)
            result = {'input_path': trace.read_text().split('\t', 1)[1].strip(),
                      'native': native, 'readonly': readonly, 'interrupt': list(interrupt), 'count': count,
                      'during_isig': during_isig, 'post': post, 'acknowledged': acknowledged,
                      'child_started': child_started,
                      'warnings': int(b'W10: Warning:' in plain(raw[offset:])),
                      'seconds': time.monotonic() - start,
                      'saved': list(saved.read_bytes()), 'source': list(source.read_bytes()),
                      'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before,
                      'raw': list(raw)}
            (ROOT / 'target/filter-input-pending-interrupt-last.json').write_text(json.dumps(result))
            assert result['saved'] == list(original) and result['source'] == list(original)
            assert result['exit'] == 0 and result['restored']
            assert not during_isig and child_started
            assert result['warnings'] == int(readonly)
            if not native:
                assert not Path(result['input_path']).parent.exists()
            return result
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


def normalized(state, phase):
    lines = [line.replace(state['input_path'], '<input>') for line in state[phase]['rows']]
    # 常設status行だけを、ACKへ使われていないphaseで除く。
    return lines if 'Press ENTER' in lines[-1] else lines[:22] + lines[23:]


rows = []
output = ROOT / 'target/filter-input-pending-interrupt-pty.json'
CASES = [(ro, key, 3) for ro in [True, False] for key in INTERRUPTS + [b'']]
CASES += [(ro, b'', count) for count in [1, 2, 4] for ro in [True, False]]
assert len(CASES) == 18
for readonly, interrupt, count in CASES:
    native = observe(readonly, interrupt, True, count)
    actual = observe(readonly, interrupt, False, count)
    differences = [key for key in ['child_started', 'warnings', 'during_isig', 'saved', 'source', 'exit', 'restored']
                   if native[key] != actual[key]]
    for phase in ['post', 'acknowledged']:
        if native[phase]['cursor'] != actual[phase]['cursor']:
            differences.append(phase + '.cursor')
        if normalized(native, phase) != normalized(actual, phase):
            differences.append(phase + '.rows')
    rows.append({'readonly': readonly, 'interrupt': list(interrupt), 'count': count,
                 'native': native, 'rust': actual, 'differences': differences})
    output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows}))
    print(readonly, list(interrupt), count, differences, flush=True)
assert len(rows) == 18
assert not any(row['differences'] for row in rows), [(row['readonly'], row['interrupt'], row['differences']) for row in rows if row['differences']]
print('Filter pending interrupt: 18 Main/Native PTY pairs matched', flush=True)
_shim.cleanup()
