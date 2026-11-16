#!/usr/bin/env python3
"""Native検索番地のcursor/register/保存byteとE486の元byteを固定Vimへ比較する。"""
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
driver = Path('target/debug/examples/ex-driver').resolve()
fingerprints = {str(path): {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
                            'mode': path.stat().st_mode} for path in [reference, driver]}
source = b'start\n\xc3\xbf\n\xed\xa0\x80\n\xf4\x90\x80\x80\n\xf8\x88\x80\x80\x80\n\xfd\xbf\xbf\xbf\xbf\xbf\n'
domains = [('ff', b'\xff'), ('unicode', b'\xc3\xbf'), ('surrogate', b'\xed\xa0\x80'),
           ('above-unicode', b'\xf4\x90\x80\x80'), ('five-byte', b'\xf8\x88\x80\x80\x80'),
           ('six-byte', b'\xfd\xbf\xbf\xbf\xbf\xbf')]
cases = []
for name, pattern in domains:
    for delimiter in [b'/', b'?']:
        address = delimiter + pattern + delimiter
        for suffix in [b'', b'print', b'delete']:
            cases.append((name, address + suffix, False))
        cases.append((name, delimiter + pattern + b'missing' + delimiter + b'print', True))
for delimiter in [b'/', b'?']:
    cases.append(('quoted-question', delimiter + b'\xed\xa0\x81\\?missing' + delimiter + b'print', True))
assert len(cases) == 50
for name, pattern in domains:
    for delimiter in [b'/', b'?']:
        for transfer in [b'copy', b'move']:
            cases.append((name, b'1' + transfer + delimiter + pattern + delimiter, False))
output = Path(os.environ.get('RV_NATIVE_ADDRESS_OBSERVATIONS', 'target/native-address-differential.json'))
output.parent.mkdir(parents=True, exist_ok=True)
rows = []
for index, (name, command, fails) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rv-native-address-') as directory:
        root = Path(directory)
        path = root / 'source'
        path.write_bytes(source)
        script = (b"set enc=utf-8\nsilent edit! ++enc=utf-8 ++bad=keep source\nnormal! gg0\nlet caught=''\ntry\nexecute '"
                  + command + b"'\ncatch\nlet caught=matchstr(v:exception,'E[0-9]\\+:.*')\nendtry\n"
                  b"function! Bytes(s)\nreturn map(range(strlen(a:s)), 'char2nr(strpart(a:s,v:val,1),1)')\nendfunction\n"
                  b"call writefile(getline(1,'$'),'native-buffer')\n"
                  b"call writefile([json_encode({'cursor':[line('.'),col('.')],'register':Bytes(@/),'kind':getregtype('/'),'error':Bytes(caught)})],'state')\nqa!\n")
        (root / 'probe').write_bytes(script)
        subprocess.run([str(reference), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe'],
                       cwd=root, capture_output=True, check=True, timeout=10)
        native = json.loads((root / 'state').read_text())
        assert bool(native['error']) == fails, (command, native)
        native['saved'] = list((root / 'native-buffer').read_bytes())
        program = {'commands': ['edit! ++enc=utf-8 ++bad=keep ' + str(path), 'normal! gg0'],
                   'byte_commands': [list(command), list(('write! ' + str(root / 'rust-buffer')).encode())],
                   'observe_register_bytes': True}
        (root / 'program').write_text(json.dumps(program))
        run = subprocess.run([str(driver), str(path), str(root / 'program'), '--commands'],
                             capture_output=True, text=True, check=True, timeout=10)
        state = json.loads(run.stdout)
        actual = {'cursor': state['cursor'], 'register': state['register_bytes']['/'][0],
                  'kind': state['register_bytes']['/'][1], 'saved': list((root / 'rust-buffer').read_bytes())}
        fields = list(actual)
        if fails:
            error = bytes(state['byte_command_output'][0])
            marker = error.find(b'E486:')
            actual['error'] = list(error[marker:] if marker >= 0 else error)
            fields.append('error')
        differences = [field for field in fields if native[field] != actual[field]]
        assert path.read_bytes() == source
        rows.append({'name': name, 'command': list(command), 'script': list(script), 'program': program,
                     'native': native, 'actual': actual, 'driver': state,
                     'compared_fields': fields, 'differences': differences})
        output.write_text(json.dumps({'fingerprints': fingerprints, 'vim_version': version,
                                      'scope': 'Cursor, search register bytes/type, saved bytes, and E486. Successful print output/display is retained but not accepted here.',
                                      'rows': rows}))
        print(index, name, differences, flush=True)
assert len(rows) == 74 and not any(row['differences'] for row in rows)
assert all(hashlib.sha256(Path(path).read_bytes()).hexdigest() == value['sha256']
           and Path(path).stat().st_mode == value['mode'] for path, value in fingerprints.items())
print('Native search addresses: 74 states, file bytes and missing-pattern diagnostics matched')
