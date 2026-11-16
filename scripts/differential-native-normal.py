#!/usr/bin/env python3
"""原バイトのNormal挿入・置換を、固定Vimの保存byte/位置/挿入registerと照合する。"""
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
rows = []
for operation in [b'i', b'r']:
    for name, character in domains:
        with tempfile.TemporaryDirectory(prefix='rust-vim-native-normal-') as temporary:
            root = Path(temporary)
            source = root / 'input'
            source.write_bytes(initial)
            command = b'normal! gg0' + operation + character
            script = (b'set encoding=utf-8 nofsync nobackup nowritebackup\n'
                      b"let v:errmsg=''\n" + command + b'\n'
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
            program = {'commands': [], 'byte_commands': [list(command)],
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
            row = {'operation': operation.decode(), 'name': name, 'command': list(command),
                   'native': state, 'rust': actual,
                   'differences': [key for key in state if state[key] != actual[key]]}
            rows.append(row)
            output.write_text(json.dumps({'reference_sha': reference_sha,
                                          'driver_sha': driver_sha, 'rows': rows}))
            print(operation.decode(), name, row['differences'], flush=True)
assert len(rows) == 14 and not any(row['differences'] for row in rows)
assert hashlib.sha256(reference.read_bytes()).hexdigest() == reference_sha
assert hashlib.sha256(driver.read_bytes()).hexdigest() == driver_sha
