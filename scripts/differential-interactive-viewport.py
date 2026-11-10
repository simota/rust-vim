#!/usr/bin/env python3
"""有効な端末画面のviewportをNative PTYから取り出して比較する。"""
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

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
VERSION = subprocess.check_output([VIM, '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
DRIVER = ROOT / 'target/debug/examples/interactive-viewport-driver'
TEXT = '\n'.join(f'L{n:02d}' for n in range(100))
SIZES = [(80, 24), (4, 3), (80, 4), (80, 5), (80, 6), (80, 10)]
# 独立した最初の24観測の入力順を保持する。
CASES = [(cols, rows, keys) for cols, rows in SIZES for keys in ['G', 'GoX\x1b', '30G', '60G']]
assert len(CASES) == 24
CASES += [(cols, rows, keys) for cols, rows in SIZES
          for keys in ['45G', '46G', '47G', '48G', 'Gk', 'G22k', 'G23k', 'G50G', 'G10G',
                       '60G30G', '60G59G', '60G48G', '60G47G', '60Ggg', 'j'*23, 'j'*24, 'j'*46]]
assert len(CASES) == 126
CASES += [(cols, rows, keys) for cols, rows in SIZES for keys in ['34G', '35G', '36G', '37G']]
assert len(CASES) == 150


def native(cols, rows, keys):
    with tempfile.TemporaryDirectory(prefix='rv-interactive-view-') as directory:
        root = Path(directory)
        source = (TEXT + '\n').encode()
        (root / 'source').write_bytes(source)
        (root / 'early.vim').write_text("""function! Observe()
  call writefile([json_encode({'topline':line('w0')-1,'cursor':[wincol()-1,winline()-1]})], 'result')
endfunction
nnoremap <silent> Q :call Observe()<CR>
""")
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', rows, cols, 0, 0))
        before = termios.tcgetattr(slave)
        raw = bytearray()

        def own_terminal():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        # Suppress the mode banner to avoid a hit-enter prompt at four columns.
        args = [VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '--cmd',
                'set shortmess+=IF noshowmode', '--cmd', 'source early.vim', 'source']
        process = subprocess.Popen(args, cwd=root, stdin=slave, stdout=slave, stderr=slave,
                                   preexec_fn=own_terminal, env={**os.environ, 'TERM': 'xterm-256color'})

        def pump(duration):
            end = time.monotonic() + duration
            while time.monotonic() < end:
                if select.select([master], [], [], min(.01, max(0, end-time.monotonic())))[0]:
                    raw.extend(os.read(master, 65536))

        def wait(predicate):
            end = time.monotonic() + 10
            while not predicate():
                if process.poll() is not None:
                    assert predicate(), (cols, rows, keys, process.returncode, bytes(raw[-2000:]))
                    return
                assert time.monotonic() < end, (cols, rows, keys, bytes(raw[-2000:]))
                pump(.01)

        try:
            wait(lambda: b'L00' in raw and not termios.tcgetattr(slave)[3] & termios.ISIG)
            os.write(master, keys.encode())
            os.write(master, b'Q')
            result = root / 'result'
            wait(lambda: result.exists() and result.read_text().endswith('\n'))
            state = json.loads(result.read_text())
            os.write(master, b':q!\r')
            wait(lambda: process.poll() is not None)
            assert process.wait() == 0 and termios.tcgetattr(slave) == before
            assert (root / 'source').read_bytes() == source
            return state
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


observations = []
for number, (cols, rows, keys) in enumerate(CASES):
    expected = native(cols, rows, keys)
    result = json.loads(subprocess.check_output([str(DRIVER)], text=True,
                        input=json.dumps({'text': TEXT, 'cols': cols, 'rows': rows, 'keys': keys})))
    differences = [key for key in ['topline', 'cursor'] if expected[key] != result[key]]
    assert result['skip'] == 0
    observations.append({'number': number, 'cols': cols, 'rows': rows, 'keys': keys,
                         'native': expected, 'rust': result, 'differences': differences})
    (ROOT / 'target/interactive-viewport-differential.json').write_text(json.dumps(
        {'vim_version': VERSION, 'observations': observations}))
    print(number, cols, rows, repr(keys), differences, flush=True)
assert len(observations) == 150
assert not any(row['differences'] for row in observations)
print('Interactive viewport: 150 Native PTY states matched', flush=True)
