#!/usr/bin/env python3
"""置換byteの診断用。未解決の不一致を全件保存し、残れば非0で終了する。"""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

vim = shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
cases = []
for initial, pattern in [('k', 'K'), ('K', 'k'), ('s', 'ſ'), ('ſ', 's'),
                         ('kKX', 'K'), ('ſsX', 's'), ('日\0本', '.'), ('a\u0301b', '.')]:
    for replacement in ['X', '&', r'\0', r'\r']:
        cases.append((initial.encode() + b'\n', f'%s/{pattern}/{replacement}/gi'))
for initial in [b'a\x80b\n', b'\xff\x80\n', b'\0a\0\n']:
    for replacement in ['X', '&', r'\1', r'\n']:
        cases.append((initial, r'%s/\(.\)/' + replacement + '/g'))
observations = []
failures = []
for index, (initial, command) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-substitute-bytes-') as directory:
        root = Path(directory)
        source = root / 'input'
        source.write_bytes(initial)
        native = subprocess.run([vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', str(source), '-c', command, '-c', "call writefile([v:errmsg], 'native-error')", '-c', 'wq!'], capture_output=True, timeout=10, cwd=root)
        error = (root / 'native-error').read_text().strip()
        assert native.returncode in [0, 1], (index, command, native.stderr)
        expected = source.read_bytes()
        source.write_bytes(initial)
        (root / 'keys').write_text(':' + command + '\r:w!\r')
        rust = subprocess.run([str(Path('target/debug/examples/ex-driver').resolve()), str(source), str(root / 'keys')], capture_output=True, timeout=10)
        assert rust.returncode == 0, (index, command, rust.stderr)
        result = {'case': index, 'initial': list(initial), 'command': command,
                  'vim': list(expected), 'rust': list(source.read_bytes()), 'native_error': error}
        observations.append(result)
        if result['vim'] != result['rust']:
            failures.append(result)
Path('target/substitute-bytes-differential.json').write_text(json.dumps({'vim_version': version, 'vim_executable': vim, 'observations': observations, 'failures': failures}, ensure_ascii=False, indent=2))
assert not failures, failures[:5]
print(f'Substitute bytes: {len(cases)} saved byte sequences matched Vim 8.2')
