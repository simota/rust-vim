#!/usr/bin/env python3
"""未知Exの元byte診断を、直接実行とNormalからの生成入力で固定Vimへ照合する。"""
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
driver = Path('target/debug/examples/ex-driver').resolve()
driver_sha = hashlib.sha256(driver.read_bytes()).hexdigest()
output = Path(os.environ.get('RV_EX_ERROR_BYTE_OBSERVATIONS', 'target/ex-error-bytes.json'))
output.parent.mkdir(parents=True, exist_ok=True)
initial = b'one\nlast\n'
domains = [('raw-ff', b'\xff'), ('unicode-ff', b'\xc3\xbf'),
           ('overlong-slash', b'\xc0\xaf'), ('surrogate', b'\xed\xa0\x80'),
           ('above-unicode', b'\xf4\x90\x80\x80'),
           ('five-byte', b'\xf8\x88\x80\x80\x80'),
           ('six-byte', b'\xfd\xbf\xbf\xbf\xbf\xbf')]
rows = []
for nested in [False, True]:
    for name, raw in domains:
        command = b'normal! :bogus' + raw + b'\r' if nested else b'bogus' + raw
        with tempfile.TemporaryDirectory(prefix='rust-vim-ex-error-bytes-') as temporary:
            root = Path(temporary)
            source = root / 'input'
            source.write_bytes(initial)
            expression = b"'" + (command[:-1] if nested else command) + b"'"
            if nested:
                expression += b' . "\\r"'
            script = (b"set encoding=utf-8\nnormal! gg0\nlet error=''\ntry\nexecute "
                      + expression + b"\ncatch\nlet error=matchstr(v:exception,'E[0-9]\\+:.*')\nendtry\n"
                      b"call writefile([error],'error','b')\n"
                      b"call writefile([json_encode({'cursor':getpos('.')[1:2],"
                      b"'text':join(getline(1,'$'),\"\\n\")})],'state')\nqa!\n")
            (root / 'probe').write_bytes(script)
            native = subprocess.run([str(reference), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE',
                                     '-es', str(source), '-S', 'probe'],
                                    cwd=root, capture_output=True, timeout=10)
            assert native.returncode == 0, (name, native.stderr)
            expected = json.loads((root / 'state').read_text())
            expected['error'] = list((root / 'error').read_bytes())
            program = {'commands': [], 'byte_commands': [list(command)], 'keys': ''}
            (root / 'program.json').write_text(json.dumps(program))
            result = subprocess.run([str(driver), str(source), str(root / 'program.json'),
                                     '--commands'], capture_output=True, text=True, timeout=10)
            assert result.returncode == 0, (name, result.stderr)
            actual = json.loads(result.stdout)
            actual = {'cursor': actual['cursor'], 'text': actual['text'],
                      'error': actual['byte_command_output'][0]}
            assert source.read_bytes() == initial
            rows.append({'name': name, 'nested': nested, 'command': list(command),
                         'native': expected, 'rust': actual,
                         'differences': [key for key in expected if expected[key] != actual[key]]})
            output.write_text(json.dumps({'reference_sha': reference_sha,
                                          'driver_sha': driver_sha, 'rows': rows}))
            print(nested, name, rows[-1]['differences'], flush=True)
assert len(rows) == 14 and not any(row['differences'] for row in rows)
assert hashlib.sha256(reference.read_bytes()).hexdigest() == reference_sha
assert hashlib.sha256(driver.read_bytes()).hexdigest() == driver_sha
