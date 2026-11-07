#!/usr/bin/env python3
"""Loaded以降の非正規UTF-8描画/折返し/上下移動を固定Vimの実画面へ比較する。"""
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

vim = shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
configs = [(20, 12, 1), (20, 12, 18), (20, 12, 19), (80, 24, 1), (80, 24, 79), (80, 24, 1025), (20, 12, 17)]
values = [0, 1, 9, 10, 13, 32, 64, 127]
cases = [(b'A' * prefix + bytes([0xc0 | (value >> 6), 0x80 | (value & 63)]) + suffix + b'B\n012345678901234567890123456789', cols, rows, keys)
         for cols, rows, prefix in configs for value in values
         for suffix in [b'', '\u0301'.encode(), b'\t'] for keys in ['$', '$h', '$hlj']]
cases += [(b'A' * prefix + bytes([0xc0 | (value >> 6), 0x80 | (value & 63)]) + suffix + b'B\n012345678901234567890123456789', cols, rows, keys)
          for cols, rows, prefix in configs for value in range(128) if value not in values
          for suffix in [b'', '\u0301'.encode(), b'\t'] for keys in ['$', '$h', '$hlj']]
cases += [(b'A' * prefix + '日'.encode() + bytes([0xc0 | (value >> 6), 0x80 | (value & 63)]) + suffix + b'B\n012345678901234567890123456789', cols, rows, keys)
          for cols, rows, prefix in [(20, 12, 19), (80, 24, 79), (80, 24, 1023)] for value in range(128)
          for suffix in [b'', b'\t'] for keys in ['$', '$h', '$hlj']]
cases += [('日\tx'.encode(), 12, 6, keys) for keys in ['l', 'vl', '$vh']]
with tempfile.TemporaryDirectory(prefix='rust-vim-overlong-view-') as directory:
    root = Path(directory)
    inputs = [(list(source), cols, rows, keys) for source, cols, rows, keys in cases]
    (root / 'inputs.json').write_text(json.dumps(inputs))
    for n, (source, _, _, _) in enumerate(cases):
        (root / str(n)).write_bytes(source)
    native = [None] * len(cases)
    for cols, rows in sorted({(c, r) for _, c, r, _ in cases}):
        indices = [n for n, (_, c, r, _) in enumerate(cases) if (c, r) == (cols, rows)]
        (root / 'probe.vim').write_text(r'''
set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos noshowcmd noshowmode noruler laststatus=0 nomore shortmess+=F scrolloff=0
let inputs=json_decode(join(readfile('inputs.json'),"\n"))
let output=[]
for index in INDICES
 execute "normal! \<Esc>"
 silent execute 'edit! '.index
 call cursor(1,1)
 execute 'normal! '.inputs[index][3]
 redraw!
 let grid=[]
 for row in range(1,&lines-1)
  call add(grid,map(range(1,&columns),'screenstring(row,v:val)'))
 endfor
 call add(output,{'case':index,'state':{'grid':grid,'screen_cursor':[winline(),wincol()],'cursor':getpos('.')[1:2]}})
 bwipeout!
endfor
call writefile([json_encode(output)],'native.json')
qa!
'''.replace('INDICES', json.dumps(indices)))
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', rows, cols, 0, 0))
        original = termios.tcgetattr(slave)
        process = subprocess.Popen([vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-S', 'probe.vim'], cwd=root,
                                   stdin=slave, stdout=slave, stderr=slave, env={**os.environ, 'TERM': 'xterm-256color'})
        trace = bytearray()
        try:
            deadline = time.monotonic() + 120
            while process.poll() is None:
                assert time.monotonic() < deadline, bytes(trace[-2000:])
                if select.select([master], [], [], .01)[0]:
                    trace.extend(os.read(master, 65536))
            assert process.wait() == 0, bytes(trace[-2000:])
            assert termios.tcgetattr(slave) == original
        finally:
            Path(f'/tmp/rust-vim-overlong-view-native-{cols}-{rows}.trace').write_bytes(trace)
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)
        observed = json.loads((root / 'native.json').read_text())
        assert len(observed) == len(indices)
        for item in observed:
            assert native[item['case']] is None
            native[item['case']] = item['state']
    rust = json.loads(subprocess.check_output(['target/debug/examples/byte-view-driver', str(root / 'inputs.json')], text=True))
assert len(cases) == len(rust) == len(native) == 10371 and all(item is not None for item in native)
observations = [{'case': n, 'input': list(source), 'cols': cols, 'rows': rows, 'keys': keys, 'native': reference, 'rust': actual}
                for n, ((source, cols, rows, keys), reference, actual) in enumerate(zip(cases, native, rust))]
failures = [item for item in observations if item['native'] != item['rust']]
Path('target/overlong-view-differential.json').write_text(json.dumps({'vim_executable': vim, 'vim_version': version,
    'observed': len(cases), 'observations': observations, 'failures': failures}, ensure_ascii=False))
assert not failures, [{k: v for k, v in item.items() if k not in ['native', 'rust']} for item in failures[:3]]
print(f'Overlong view: {len(cases)} terminal grids/cursors matched Vim 8.2; incremental/full output identical (codec excluded)')
