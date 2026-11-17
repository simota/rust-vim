#!/usr/bin/env python3
"""Unicode shell変換756条件と通常fileの既定の保護をNativeへ照合する。"""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VIM = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
DRIVER = ROOT / 'target/debug/examples/ex-driver'
FIXTURE = ROOT / 'crates/rust-vim/tests/fixtures/native_shell_unicode.json'
OUTPUT = Path(os.environ.get('RV_SHELL_UNICODE_OBSERVATIONS', ROOT / 'target/shell-unicode.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
VERSION = subprocess.check_output([str(VIM), '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ') and 'Included patches: 1-3995\n' in VERSION
FIXED = json.loads(FIXTURE.read_text())
assert len(FIXED['rows']) == 756
PROBE = """set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 stmp shell=/bin/sh nobackup nowritebackup nofsync
edit! ++enc=utf-8 ++bad=keep input
call writefile(getline(1,'$'),'buffer','b')
let v:errmsg=''
silent! execute readfile('shell-command','b')[0]
call writefile([v:errmsg],'shell-error','b')
let v:errmsg=''
silent! execute readfile('normal-command','b')[0]
call writefile([v:errmsg],'normal-error','b')
write! ++enc=utf-8 kept
call writefile([&fenc],'fenc','b')
qa!
"""


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


fingerprints = {str(path): fingerprint(path) for path in [VIM, DRIVER, FIXTURE, Path(__file__)]}
assert fingerprints[str(VIM)]['sha256'] == FIXED['vim_sha256']
rows = []
environment = {**os.environ, 'LC_ALL': 'C.UTF-8', 'LANGUAGE': 'C', 'SHELL': '/bin/sh'}
try:
    with tempfile.TemporaryDirectory(prefix='rv-shell-unicode-') as directory:
        work = Path(directory)
        for index, expected in enumerate(FIXED['rows']):
            row = {'fixture': expected}
            rows.append(row)
            body = b'A' + bytes(expected['unit']) + b'B\n'
            name = expected['name']
            options = ('++bin' if expected['binary'] else '++nobin') + ' ++enc=' + name + ' ++ff=' + expected['ff']
            value = int(expected['label'], 16) if expected['label'].startswith('0x') else 0
            protected = (name.startswith('ucs-2') and value >= 0x10000) or (name.startswith('utf-16') and value > 0x10ffff)
            row['protected'] = protected
            for side in ['native', 'rust']:
                case = work / f'{index}-{side}'
                case.mkdir()
                (case / 'input').write_bytes(body)
                before = fingerprint(case / 'input')
                if side == 'native':
                    (case / 'shell-command').write_text('write ' + options + ' !cat > shell')
                    (case / 'normal-command').write_text('write ' + options + ' normal')
                    (case / 'probe.vim').write_text(PROBE)
                    result = subprocess.run([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE',
                                             '-es', '-S', 'probe.vim'], cwd=case,
                                            env=environment, capture_output=True, timeout=15)
                    assert result.returncode == 0, (row, result.stderr)
                    row[side] = {key: list((case / key).read_bytes()) for key in
                                 ['shell', 'normal', 'kept', 'buffer', 'fenc', 'shell-error', 'normal-error']}
                    assert all(row[side][key] == expected[key] for key in ['shell', 'normal', 'buffer']), row
                    assert not row[side]['shell-error'] and not row[side]['normal-error'], row
                else:
                    (case / 'protected').write_bytes(b'sentinel')
                    commands = ['edit! ++enc=utf-8 ++bad=keep input', 'write ' + options + ' !cat > shell',
                                'write! ' + options + ' protected', 'write! ++enc=utf-8 kept']
                    (case / 'program.json').write_text(json.dumps({
                        'commands': ['set stmp shell=/bin/sh'], 'byte_commands': [list(command.encode()) for command in commands],
                        'observe_file_encoding_bytes': True}))
                    result = subprocess.run([str(DRIVER), 'input', 'program.json', '--commands'],
                                            cwd=case, env=environment, capture_output=True, timeout=15)
                    assert result.returncode == 0, (row, result.stderr)
                    state = json.loads(result.stdout)
                    row[side] = {'state': state, 'fenc': state['file_encoding_bytes'],
                                 **{key: list((case / key).read_bytes()) if (case / key).exists() else None
                                    for key in ['shell', 'kept', 'protected']}}
                    assert not re.search(rb'E[0-9]+:', bytes(state['byte_command_output'][1])), row
                    if protected:
                        assert row[side]['protected'] == list(b'sentinel'), row
                        assert '文字コードで表現できない文字があります'.encode() in bytes(state['byte_command_output'][2]), row
                    else:
                        assert row[side]['protected'] == expected['normal'], row
                assert fingerprint(case / 'input') == before, row
            native, rust = row['native'], row['rust']
            assert native['shell'] == rust['shell'] == expected['shell'], row
            assert native['kept'] == rust['kept'] == list(body), row
            assert native['fenc'] == rust['fenc'] == list(b'utf-8'), row
            row['matched'] = True
            if index % 100 == 0:
                print('Unicode shell encoding:', index, '/', len(FIXED['rows']), 'matched', flush=True)
finally:
    OUTPUT.write_text(json.dumps({'fingerprints': fingerprints, 'vim_version': VERSION, 'rows': rows}))
    assert all(fingerprint(Path(path)) == expected for path, expected in fingerprints.items())
assert len(rows) == 756 and all(row['matched'] for row in rows)
print('Unicode shell encoding: 756 Native bytes, buffer retention and regular-file protection matched', flush=True)
