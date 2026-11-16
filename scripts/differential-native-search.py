#!/usr/bin/env python3
"""検索registerとNormal入力のNative文字値、cursor、元byteを固定Vimへ比較する。"""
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
source = b'start\n\xc3\xbf\n\xed\xa0\x80\n\xf4\x90\x80\x80\n\xf8\x88\x80\x80\x80\n\xfd\xbf\xbf\xbf\xbf\xbf\n'
domains = [('raw-ff', b'\xff'), ('unicode-ff', b'\xc3\xbf'),
           ('surrogate', b'\xed\xa0\x80'), ('above-unicode', b'\xf4\x90\x80\x80'),
           ('five-byte', b'\xf8\x88\x80\x80\x80'), ('six-byte', b'\xfd\xbf\xbf\xbf\xbf\xbf')]
output = Path(os.environ.get('RV_NATIVE_SEARCH_DIFFERENTIAL', 'target/native-search-differential.json'))
output.parent.mkdir(parents=True, exist_ok=True)
rows = []
for mode in ['register', 'normal']:
    for name, pattern in domains:
        with tempfile.TemporaryDirectory(prefix='rv-native-search-') as directory:
            root = Path(directory)
            path = root / 'source'
            path.write_bytes(source)
            operation = (b'let @/=pattern\nnormal! n\n' if mode == 'register'
                         else b'execute "normal! /".pattern."\\<CR>"\n')
            script = (b"set enc=utf-8\nsilent edit! ++enc=utf-8 ++bad=keep source\nnormal! gg0\nlet pattern='"
                      + pattern + b"'\nlet caught=''\ntry\n" + operation + b'''catch
let caught=v:exception
endtry
call writefile([json_encode({'cursor':[line('.'),col('.')],'register':map(range(strlen(@/)), 'char2nr(strpart(@/,v:val,1),1)'),'kind':getregtype('/'),'error':!empty(caught)})],'state')
qa!
''')
            (root / 'probe').write_bytes(script)
            subprocess.run([str(reference), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe'],
                           cwd=root, capture_output=True, check=True, timeout=10)
            native = json.loads((root / 'state').read_text())
            assert not native['error'], (mode, name, native)
            program = {'commands': ['edit! ++enc=utf-8 ++bad=keep ' + str(path), 'normal! gg0'],
                       'byte_commands': [list(b'normal! n' if mode == 'register' else b'normal! /' + pattern + b'\r')],
                       'observe_register_bytes': True}
            if mode == 'register':
                program['byte_registers'] = [['/', list(pattern), 'v']]
            (root / 'program').write_text(json.dumps(program))
            result = subprocess.run([str(driver), str(path), str(root / 'program'), '--commands'],
                                    capture_output=True, text=True, check=True, timeout=10)
            rust = json.loads(result.stdout.splitlines()[-1])
            differences = [field for field, expected, actual in [
                ('cursor', native['cursor'], rust['cursor']),
                ('register', native['register'], rust['register_bytes']['/'][0]),
                ('kind', native['kind'], rust['register_bytes']['/'][1])] if expected != actual]
            assert path.read_bytes() == source
            rows.append({'mode': mode, 'name': name, 'pattern': list(pattern), 'script': list(script),
                         'program': program, 'native': native, 'rust': rust, 'differences': differences})
            output.write_text(json.dumps({'reference_sha256': reference_sha, 'driver_sha256': driver_sha,
                                          'version': version, 'rows': rows}, ensure_ascii=False))
            print(mode, name, differences, flush=True)
assert len(rows) == 12 and not any(row['differences'] for row in rows)
assert hashlib.sha256(reference.read_bytes()).hexdigest() == reference_sha
assert hashlib.sha256(driver.read_bytes()).hexdigest() == driver_sha
