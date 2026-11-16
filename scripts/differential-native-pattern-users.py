#!/usr/bin/env python3
"""global/置換のNative pattern共有・再利用・診断byteを固定Vimと比較する。"""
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
source = b'start\n\xc3\xbf\n\xc3\xbf\xcc\x81\n\xed\xa0\x80\n\xf4\x90\x80\x80\n\xf8\x88\x80\x80\x80\n\xfd\xbf\xbf\xbf\xbf\xbf\nlast\n'
domains = [('ff', b'\xff'), ('unicode', b'\xc3\xbf'), ('surrogate', b'\xed\xa0\x80'),
           ('above-unicode', b'\xf4\x90\x80\x80'), ('five-byte', b'\xf8\x88\x80\x80\x80'),
           ('six-byte', b'\xfd\xbf\xbf\xbf\xbf\xbf')]
output = Path(os.environ.get('RV_NATIVE_PATTERN_USERS_OBSERVATIONS', 'target/native-pattern-users.json'))
output.parent.mkdir(parents=True, exist_ok=True)
rows = []
for name, raw in domains:
    for mode in ['global', 'invert', 'global-reuse', 'substitute', 'substitute-reuse', 'shared-slot',
                 'substitute-repeat', 'substitute-last', 'search-slot', 'nested',
                 'global-missing', 'global-every-line', 'substitute-missing']:
        diagnostic = mode in ['global-missing', 'global-every-line', 'substitute-missing']
        pattern = b'^\\|' + raw if mode == 'global-every-line' else raw + b'missing' if diagnostic else raw
        if mode in ['global', 'invert', 'global-missing', 'global-every-line']:
            commands = [(b'v' if mode in ['invert', 'global-every-line'] else b'g') + b'/' + pattern + b'/delete']
        elif mode == 'global-reuse':
            commands = [b'g//delete']
        elif mode == 'substitute-reuse':
            commands = [b'%s//X/g']
        elif mode in ['substitute-repeat', 'substitute-last']:
            commands = [b'%s/' + pattern + b'/X/n', b'%&' if mode == 'substitute-repeat' else b'%~']
        elif mode == 'search-slot':
            commands = [b'%s/start/X/n', b'%s\\/X/g']
        elif mode == 'nested':
            commands = [b'g/' + pattern + b'/s//X/g']
        elif mode == 'shared-slot':
            commands = [b'%s/' + pattern + b'/X/n', b'g\\&delete']
        else:
            commands = [b'%s/' + pattern + b'/X/g']
        reused = mode in ['global-reuse', 'substitute-reuse', 'search-slot']
        original = b'start\nlast\n' if diagnostic else source
        with tempfile.TemporaryDirectory(prefix='rv-native-pattern-users-') as directory:
            root = Path(directory)
            path = root / 'source'
            path.write_bytes(original)
            script = b"set enc=utf-8\nsilent edit! ++enc=utf-8 ++bad=keep source\nnormal! gg0\n"
            if reused:
                script += b"let @/='" + pattern + b"'\n"
            script += (b"let caught=''\nredir => output\ntry\n"
                       + b'\n'.join(b"execute '" + command + b"'" for command in commands)
                       + b"\ncatch\nlet caught=matchstr(v:exception,'E[0-9]\\+:.*')\nendtry\nredir END\n"
                       b"function! Bytes(s)\nreturn map(range(strlen(a:s)), 'char2nr(strpart(a:s,v:val,1),1)')\nendfunction\n"
                       b"call writefile(getline(1,'$'),'native-buffer')\n"
                       b"call writefile([json_encode({'cursor':[line('.'),col('.')],'register':Bytes(@/),'kind':getregtype('/'),'error':Bytes(caught),'output':Bytes(output)})],'state')\nqa!\n")
            (root / 'probe').write_bytes(script)
            subprocess.run([str(reference), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe'],
                           cwd=root, capture_output=True, check=True, timeout=10)
            native = json.loads((root / 'state').read_text())
            assert bool(native['error']) == (mode == 'substitute-missing'), (mode, native)
            native['saved'] = list((root / 'native-buffer').read_bytes())
            program = {'commands': ['edit! ++enc=utf-8 ++bad=keep ' + str(path), 'normal! gg0'],
                       'byte_commands': [list(command) for command in commands]
                                        + [list(('write! ' + str(root / 'rust-buffer')).encode())],
                       'observe_register_bytes': True}
            if reused:
                program['byte_registers'] = [['/', list(pattern), 'v']]
            (root / 'program').write_text(json.dumps(program))
            run = subprocess.run([str(driver), str(path), str(root / 'program'), '--commands'],
                                 capture_output=True, text=True, check=True, timeout=10)
            state = json.loads(run.stdout)
            actual = {'cursor': state['cursor'], 'register': state['register_bytes']['/'][0],
                      'kind': state['register_bytes']['/'][1], 'saved': list((root / 'rust-buffer').read_bytes())}
            fields = list(actual)
            if diagnostic:
                actual['report'] = state['byte_command_output'][0]
                native['report'] = native['error'] if mode == 'substitute-missing' else native['output'][1:]
                fields.append('report')
            differences = [field for field in fields if native[field] != actual[field]]
            assert path.read_bytes() == original
            rows.append({'name': name, 'mode': mode, 'commands': [list(command) for command in commands],
                         'script': list(script), 'program': program, 'source': list(original),
                         'native': native, 'actual': actual, 'driver': state,
                         'compared_fields': fields, 'differences': differences})
            output.write_text(json.dumps({'fingerprints': fingerprints, 'vim_version': version, 'rows': rows}))
            print(name, mode, differences, flush=True)
assert len(rows) == 78 and not any(row['differences'] for row in rows)
assert all(hashlib.sha256(Path(path).read_bytes()).hexdigest() == value['sha256']
           and Path(path).stat().st_mode == value['mode'] for path, value in fingerprints.items())
print('Native global/substitute patterns: 60 successful states and 18 diagnostics matched')
