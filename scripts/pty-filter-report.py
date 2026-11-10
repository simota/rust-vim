#!/usr/bin/env python3
"""短いfilterの可変report・W10・ACKと保存を実Main/Nativeで比較する。"""
import fcntl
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

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
VERSION = subprocess.check_output([VIM, '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
BINARY = str(Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve())
SCREEN = str(ROOT / 'target/debug/examples/command-screen')


def observe(report, count, readonly, temporary, native, preserve=False):
    with tempfile.TemporaryDirectory(prefix='rv-filter-report-') as directory:
        root = Path(directory)
        source, saved, child = [root / name for name in ['source', 'saved', 'child']]
        original = b'abcdef\nnext\nlast\nend\n'
        source.write_bytes(original)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        raw = bytearray()

        def own_terminal():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        args = [VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else [BINARY]
        process = subprocess.Popen(args + [str(source)], stdin=slave, stdout=slave,
                                   stderr=slave, preexec_fn=own_terminal,
                                   env={**os.environ, 'TERM': 'xterm-256color', 'SHELL': '/bin/sh'})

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
            wait(lambda: b'abcdef' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw) and not termios.tcgetattr(slave)[3] & termios.ISIG)
            settings = f":set report={report} {'ro' if readonly else 'noro'} {'shelltemp' if temporary else 'noshelltemp'}\r"
            os.write(master, settings.encode())
            pump(.15)
            # 設定のエラーが次のfilterのACKとして隠れないことも確認する。
            configured = screen()
            offset = len(raw)
            os.write(master, (f':1,{count}!head -n {count if preserve else 1}; touch {child}\r').encode())
            wait(child.exists)
            pump(.25)
            post = screen()
            if 'Press ENTER' in post['rows'][-1]:
                os.write(master, b'\r')
                pump(.2)
            acknowledged = screen()
            os.write(master, (':wq! ' + str(saved) + '\r').encode())
            wait(lambda: process.poll() is not None)
            result = {'configured': configured, 'post': post, 'acknowledged': acknowledged,
                      'saved': list(saved.read_bytes()), 'source': list(source.read_bytes()),
                      'warnings': int(b'W10: Warning:' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw[offset:])),
                      'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before}
            expected = original if preserve else b'abcdef\n' + b''.join(original.splitlines(keepends=True)[count:])
            assert bytes(result['saved']) == expected and bytes(result['source']) == original
            assert result['exit'] == 0 and result['restored']
            assert result['warnings'] == int(readonly)
            return result
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


def normalized(state, phase):
    lines = state[phase]['rows']
    # 常設status行だけを、ACKへ使われていないphaseで除く。
    return lines if 'Press ENTER' in lines[-1] else lines[:22] + lines[23:]


CASES = [(report, count, ro, temporary)
         for temporary in [True, False] for ro in [False, True]
         for report in [0, 1, 2, 3, 10] for count in [1, 3]]
rows = []
output = Path(os.environ.get('RV_FILTER_REPORT_OBSERVATIONS', ROOT / 'target/filter-report-pty.json'))
CASES = [(report, count, ro, temporary, preserve) for preserve in [False, True]
         for report, count, ro, temporary in CASES]
for report, count, readonly, temporary, preserve in CASES:
    native = observe(report, count, readonly, temporary, True, preserve)
    actual = observe(report, count, readonly, temporary, False, preserve)
    differences = [key for key in ['saved', 'source', 'warnings', 'exit', 'restored'] if native[key] != actual[key]]
    for phase in ['configured', 'post', 'acknowledged']:
        if native[phase]['cursor'] != actual[phase]['cursor']:
            differences.append(phase + '.cursor')
        if normalized(native, phase) != normalized(actual, phase):
            differences.append(phase + '.rows')
    rows.append({'report': report, 'count': count, 'readonly': readonly, 'temporary': temporary, 'preserve': preserve,
                 'native': native, 'rust': actual, 'differences': differences})
    output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows}))
    print(report, count, readonly, temporary, differences, flush=True)
assert len(rows) == 80
assert not any(row['differences'] for row in rows), [(i, row['differences']) for i, row in enumerate(rows) if row['differences']]
print('Filter report: 80 Main/Native PTY pairs matched', flush=True)
