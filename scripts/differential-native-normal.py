#!/usr/bin/env python3
"""原バイトと符号化キーのNormal操作を、固定Vimの保存byte/位置/挿入registerと照合する。"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


reference = Path(os.environ.get('RV_COMPLETION_VIM') or shutil.which('vim')).resolve()
version = subprocess.check_output([str(reference), '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Big version without GUI' in version
reference_sha = hashlib.sha256(reference.read_bytes()).hexdigest()
output = Path(os.environ.get('RV_NATIVE_NORMAL_OBSERVATIONS', 'target/native-normal.json'))
output.parent.mkdir(parents=True, exist_ok=True)
driver = Path('target/debug/examples/ex-driver').resolve()
driver_sha = hashlib.sha256(driver.read_bytes()).hexdigest()
initial = b'one\nlast\n'
domains = [
    ('raw-ff', b'\xff'), ('unicode-ff', b'\xc3\xbf'),
    ('overlong-slash', b'\xc0\xaf'), ('surrogate', b'\xed\xa0\x80'),
    ('above-unicode', b'\xf4\x90\x80\x80'),
    ('five-byte', b'\xf8\x88\x80\x80\x80'),
    ('six-byte', b'\xfd\xbf\xbf\xbf\xbf\xbf'),
]
character_cases = [
    (operation.decode(), name, b'normal! gg0' + operation + character, [])
    for operation in (b'i', b'r')
    for name, character in domains
]
key_cases = [
    ('insert', 'left', b'normal! gg0A1\x80kl2', []),
    ('insert', 'right', b'normal! gg0i1\x80kr2', []),
    ('insert', 'backspace', b'normal! gg0A1\x80kb2', []),
    ('insert', 'modifier-left', b'normal! gg0A1\x80\xfc\x04\x80kl2', []),
    ('insert', 'literal-special-byte', b'normal! gg0A\x80\xfeX', []),
    ('insert', 'unicode-c1', b'normal! gg0A\xc2\x80', []),
    ('insert', 'unicode-trailing-80', b'normal! gg0A\xc4\x80', []),
    ('normal', 'left', b'normal! gg0$\x80klx', []),
    ('normal', 'remap-left', b'normal gg0$\x80kl', ['nnoremap <Left> x']),
    ('normal', 'noremap-left', b'normal! gg0$\x80kl', ['nnoremap <Left> x']),
    ('normal', 'modifier-prefix', b'normal gg0$\x80\xfc\x04\x80kl', ['nnoremap <C-Left> x']),
    ('normal', 'shifted-key', b'normal gg0$\x80#4', ['nnoremap <S-Left> x']),
    ('normal', 'whole-range', b'%normal! A1\x80kl2', []),
    ('normal', 'ctrl-left-punctuation', b'normal! gg06l\x80\xfdU', ['normal! gg0A.two three']),
    ('normal', 'shift-left-punctuation', b'normal! gg06l\x80#4', ['normal! gg0A.two three']),
    ('normal', 'capital-b', b'normal! gg06lB', ['normal! gg0A.two three']),
    ('normal', 'delete-capital-b', b'normal! gg06ldB', ['normal! gg0A.two three']),
    ('insert', 'ctrl-right-punctuation', b'normal! gg0li\x80\xfc\x04\x80krZ', ['normal! gg0A.two three']),
]
rows = []
for operation, name, command, setup in character_cases + key_cases:
    with tempfile.TemporaryDirectory(prefix='rust-vim-native-normal-') as temporary:
        root = Path(temporary)
        source = root / 'input'
        source.write_bytes(initial)
        script = (b'set encoding=utf-8 nofsync nobackup nowritebackup\n'
                  + b''.join(item.encode() + b'\n' for item in setup)
                  + b"let v:errmsg=''\n" + command + b'\n'
                  b"call writefile([json_encode({'cursor':getpos('.')[1:2],"
                  b"'error':v:errmsg})],'state')\n"
                  b"call writefile([getreg('.')],'dot','b')\n"
                  b'write! native-saved\nqa!\n')
        (root / 'probe').write_bytes(script)
        native = subprocess.run([str(reference), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE',
                                 '-es', str(source), '-S', 'probe'],
                                cwd=root, capture_output=True, timeout=10)
        assert native.returncode == 0, (name, native.stderr)
        state = json.loads((root / 'state').read_text())
        state['dot'] = list((root / 'dot').read_bytes())
        state['saved'] = list((root / 'native-saved').read_bytes())
        program = {'commands': setup, 'byte_commands': [list(command)],
                   'observe_register_bytes': True,
                   'keys': ':write! ' + str(root / 'rust-saved') + '\r'}
        (root / 'program.json').write_text(json.dumps(program))
        rust = subprocess.run([str(driver), str(source), str(root / 'program.json'),
                               '--commands'], capture_output=True, text=True, timeout=10)
        assert rust.returncode == 0, (name, rust.stderr)
        actual = json.loads(rust.stdout)
        actual = {'cursor': actual['cursor'],
                  'error': bytes(actual['byte_command_output'][0]).decode(),
                  'dot': actual['register_bytes']['.'][0],
                  'saved': list((root / 'rust-saved').read_bytes())}
        assert source.read_bytes() == initial
        row = {'operation': operation, 'name': name, 'command': list(command),
               'native': state, 'rust': actual,
               'differences': [key for key in state if state[key] != actual[key]]}
        rows.append(row)
        output.write_text(json.dumps({'reference_sha': reference_sha,
                                      'driver_sha': driver_sha, 'rows': rows}))
        print(operation, name, row['differences'], flush=True)
assert len(rows) == 32 and not any(row['differences'] for row in rows)
assert hashlib.sha256(reference.read_bytes()).hexdigest() == reference_sha
assert hashlib.sha256(driver.read_bytes()).hexdigest() == driver_sha
