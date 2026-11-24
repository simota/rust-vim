#!/usr/bin/env python3
"""単一ウィンドウの :quit の終了判定・範囲・診断を固定Vimと比較する。"""
import itertools
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
DRIVER = Path(os.environ.get('RV_EX_DRIVER', ROOT / 'target/debug/examples/ex-driver')).resolve()
OUTPUT = Path(os.environ.get('RV_QUIT_OBSERVATIONS', ROOT / 'target/quit.json'))
INITIAL = b'one\ntwo\n'
ENV = {**os.environ, 'TERM': 'xterm-256color'}
NATIVE = r'''
let s:error = ''
let s:quit = v:true
set nofixeol nobackup nowritebackup
if readfile('dirty')[0] == '1'
  set modified
endif
function! Report()
  let error = substitute(s:error, '^Vim\%(([^)]*)\)\?:', '', '')
  let state = {'quit': s:quit, 'number': &nu, 'cursor': getpos('.')[1:2],
        \ 'modified': (&modified == 1), 'displayed': map(range(strlen(error)), 'char2nr(strpart(error, v:val, 1))'),
        \ 'reported': v:errmsg}
  call writefile([json_encode(state)], 'observed')
endfunction
autocmd VimLeavePre * call Report()
try
  execute join(readfile('command', 'b'), "\n")
catch
  let s:error = v:exception
endtry
let s:quit = v:false
qa!
'''

FORMS = [
    b'q', b'q!', b'q 0', b'q 01', b'q 000', b'q 1000000000000000000000000000000',
    b'q -1', b'q +1', b'q 2x', b'q 0x', b'q 1 !', b'q! 1x', b'q !!', b'q 1\t xx',
    b'q extra', b'q 1 extra', b'q e\\|x', b'q e\\\\|x', b'q \x16|x', b'q \x16\nxx', b'q \xff',
    b'0q', b'1q', b'2q', b'%q', b'0,1q', b'1,0q', b'2,1q', b'1,2q', b'-q',
    b'.,$q', b'$q', b'.q', b'.-1q', b'0-1q', b'q 5 2', b'q1', b'2q 0', b'2q x',
    b"'aq", b'/one/q', b'q! extra', b'q " comment', b': q 1',
    b'0;.q', b'0;.+1q', b'0;.-1q', b'0;0q', b'q \\"comment', b'q \x16"quoted',
]


def compare(root, command, dirty):
    (root / 'source').write_bytes(INITIAL)
    (root / 'command').write_bytes(command)
    (root / 'dirty').write_text(f'{int(dirty)}\n')
    (root / 'script').write_text(NATIVE)
    native_run = subprocess.run([VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '--not-a-term',
                                 'source', '-S', 'script'], cwd=root, env=ENV, stdin=subprocess.DEVNULL,
                                capture_output=True, check=True, timeout=10)
    native = json.loads((root / 'observed').read_bytes())
    native['saved'] = list((root / 'source').read_bytes())
    (root / 'program').write_text(json.dumps({
        'commands': ['set modified'] if dirty else [], 'byte_commands': [list(command)],
        'observed_options': ['nu'], 'observe_quit': True, 'observe_modified': True,
    }))
    rust_run = subprocess.run([str(DRIVER), 'source', 'program', '--commands'], cwd=root, env=ENV,
                              capture_output=True, check=True, timeout=10)
    result = json.loads(rust_run.stdout)
    rust = {'quit': result['quit'], 'number': result['options']['nu']['local'],
            'modified': result['modified'], 'cursor': result['cursor'],
            'displayed': result['byte_command_output'][0], 'saved': list((root / 'source').read_bytes())}
    differences = [field for field in rust if rust[field] != native[field]]
    return {'command': list(command), 'dirty': dirty, 'native': native, 'rust': rust,
            'exit': [native_run.returncode, rust_run.returncode], 'differences': differences}


def main():
    version = subprocess.check_output([VIM, '--version'], text=True)
    assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Included patches: 1-3995\n' in version
    rows = []
    with tempfile.TemporaryDirectory(prefix='rv-quit-differential-') as directory:
        for index, (form, prefix, dirty) in enumerate(itertools.product(
                FORMS, (b'', b'silent ', b'silent! '), (False, True))):
            root = Path(directory) / str(index)
            root.mkdir()
            rows.append(compare(root, prefix + form + b' | set nu', dirty))
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps({'version': version, 'rows': rows}))
    failures = [(bytes(row['command']), row['dirty'], row['differences']) for row in rows if row['differences']]
    assert len(rows) == 300 and not failures, failures
    print(f'Quit: {len(rows)} fixed-Vim states, diagnostics, and source files matched')


if __name__ == '__main__':
    main()
