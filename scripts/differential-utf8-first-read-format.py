#!/usr/bin/env python3
"""UTF8の最初の64KiBをまたぐ改行形式判定をNativeで照合する。"""
import hashlib
import itertools
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
VERSION = subprocess.check_output([VIM, '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
CASES = [(b'A' * size + b'\r\n', bom) for size, bom in
         itertools.product([65532, 65533, 65534, 65535, 65536, 65537, 65538, 140000], [False, True])]
assert len(CASES) == 16
CASES += [(b'A' * size + b'\r\n', bom) for size, bom in
          itertools.product([65529, 65530, 65531], [False, True])]
assert len(CASES) == 22
rows = []
output = ROOT / 'target/utf8-first-read-format-differential.json'
with tempfile.TemporaryDirectory(prefix='rv-first-read-format-') as directory:
    root = Path(directory)
    inputs = [(b'\xef\xbb\xbf' if bom else b'') + body for body, bom in CASES]
    for number, data in enumerate(inputs):
        (root / str(number)).write_bytes(data)
    (root / 'inputs').write_text(json.dumps([list(data) for data in inputs]))
    (root / 'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nobackup nowritebackup
let rows=[]
for n in range(22)
 execute 'edit! ++enc=utf-8 '.n
 call writefile(getline(1,'$'),'body'.n,'b')
 call add(rows,{'ff':&ff,'bom':&bomb,'eol':&eol})
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
    subprocess.run([VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe'],
                   cwd=root, capture_output=True, timeout=30, check=True)
    references = json.loads((root / 'result').read_text())
    for loaded, forced in itertools.product([False, True], [False, True]):
        args = [str(ROOT / 'target/debug/examples/codec-driver'), str(root / 'inputs')]
        if loaded:
            args.append('--loaded')
        if forced:
            args += ['--encoding', 'utf-8']
        actual = json.loads(subprocess.check_output(args, text=True, timeout=30))
        assert len(actual) == len(references) == 22
        for number, (expected, state) in enumerate(zip(references, actual)):
            expected_body = (root / ('body' + str(number))).read_bytes()
            differences = []
            if state['format'].lower() != expected['ff']:
                differences.append('format')
            if state['bom'] != bool(expected['bom']) or state['endofline'] != bool(expected['eol']):
                differences.append('options')
            if bytes(state['bytes']) != expected_body:
                differences.append('body_bytes')
            if (root / str(number)).read_bytes() != inputs[number]:
                differences.append('source_bytes')
            rows.append({'number': number, 'loaded': loaded, 'forced': forced,
                         'input_len': len(inputs[number]), 'input_sha256': hashlib.sha256(inputs[number]).hexdigest(),
                         'native': expected, 'rust_format': state['format'], 'rust_bom': state['bom'],
                         'rust_eol': state['endofline'], 'native_body_sha256': hashlib.sha256(expected_body).hexdigest(),
                         'rust_body_sha256': hashlib.sha256(bytes(state['bytes'])).hexdigest(), 'differences': differences})
            output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows}))
            print(number, loaded, forced, differences, flush=True)
assert len(rows) == 88
assert not any(row['differences'] for row in rows), [(row['number'], row['loaded'], row['forced'], row['differences']) for row in rows if row['differences']]
print('UTF8 first read: 88 formats/options/full bodies matched Native', flush=True)
