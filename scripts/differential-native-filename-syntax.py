#!/usr/bin/env python3
"""filename修飾子の原byte構文136入力を、固定golden・Native・実driverで比較する。"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VIM = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
DRIVER = ROOT / 'target/debug/examples/filename-substitution-driver'
FIXTURE = ROOT / 'crates/rv-engine/tests/fixtures/native_filename_syntax.json'
OUTPUT = Path(os.environ.get('RV_NATIVE_FILENAME_SYNTAX_OBSERVATIONS', ROOT / 'target/native-filename-syntax.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
version = subprocess.check_output([str(VIM), '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Big version without GUI' in version
paths = [VIM, DRIVER, FIXTURE, Path(__file__)]
fingerprints = {str(path): {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
                            'mode': path.stat().st_mode} for path in paths}
fixture = json.loads(FIXTURE.read_text())
cases = fixture['rows']
assert len(cases) == 136
quote = lambda value: '"' + ''.join('\\x%02x' % byte for byte in value) + '"'
with tempfile.TemporaryDirectory(prefix='rv-native-filename-syntax-') as directory:
    root = Path(directory)
    script = ['set enc=utf-8 noignorecase', 'let rows=[]',
              "function! Bytes(s)\nreturn map(range(strlen(a:s)), 'char2nr(strpart(a:s,v:val,1),1)')\nendfunction"]
    for row in cases:
        case = row['input']
        pattern, replacement = bytes(case['pattern']), bytes(case['replacement'])
        modifier = (b':gs/' if case['global'] else b':s/') + pattern + b'/' + replacement + b'/'
        script += ["let v:errmsg=''",
                   'let text=substitute(' + quote(case['data']) + ',' + quote(pattern) + ','
                   + quote(replacement) + ',' + quote(b'g' if case['global'] else b'') + ')',
                   'let sub={"bytes":Bytes(text),"error":Bytes(v:errmsg)}',
                   "let v:errmsg=''", 'let text=fnamemodify(' + quote(case['data']) + ',' + quote(modifier) + ')',
                   'call add(rows,{"substitute":sub,"modifier":{"bytes":Bytes(text),"error":Bytes(v:errmsg)}})']
    script += ['call writefile([json_encode(rows)],"result")', 'qa!']
    (root / 'probe').write_text('\n'.join(script) + '\n')
    OUTPUT.with_name(OUTPUT.stem + '-probe.vim').write_text('\n'.join(script) + '\n')
    run = subprocess.run([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe'],
                         cwd=root, capture_output=True, timeout=30)
    native = json.loads((root / 'result').read_text())
    OUTPUT.with_name(OUTPUT.stem + '-native.json').write_text(json.dumps({
        'exit': run.returncode, 'stdout': list(run.stdout), 'stderr': list(run.stderr), 'rows': native}))
assert run.returncode == 1 and len(native) == 136
assert [i for i, row in enumerate(native) if row['substitute']['error'] or row['modifier']['error']] == [130, 131]
program = [{'bytes': row['input']['data'], 'pattern_bytes': row['input']['pattern'],
            'replacement_bytes': row['input']['replacement'], 'global': row['input']['global'],
            'ignore_case': row['input']['ignore_case']} for row in cases]
actual = json.loads(subprocess.check_output([str(DRIVER)], input=json.dumps(program).encode(), timeout=30))
assert len(actual) == 136
rows = []
for index, (source, expected, value) in enumerate(zip(cases, native, actual)):
    reference = expected['modifier']
    differences = []
    if expected != source['native']:
        differences.append('fixed_golden')
    if expected['substitute'] != reference:
        differences.append('function_modifier')
    if value['bytes'] != reference['bytes']:
        differences.append('bytes')
    if bool(value['error']) != bool(reference['error']):
        differences.append('error')
    if list((value['native_error'] or '').encode()) != reference['error']:
        differences.append('native_error')
    rows.append({'input': source['input'], 'native': expected, 'actual': value, 'differences': differences})
    print(index, source['input']['name'], source['input']['mode'], differences, flush=True)
OUTPUT.write_text(json.dumps({'fingerprints': fingerprints, 'native_exit': run.returncode,
                             'rows': rows}, indent=2))
assert not any(row['differences'] for row in rows)
assert all(hashlib.sha256(Path(path).read_bytes()).hexdigest() == value['sha256']
           and Path(path).stat().st_mode == value['mode'] for path, value in fingerprints.items())
print('Native filename syntax: 136 golden/Native/driver outputs and diagnostics matched')
