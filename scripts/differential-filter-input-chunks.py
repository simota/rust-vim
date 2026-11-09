#!/usr/bin/env python3
"""変換前8192byteとBOMのfilter入力write境界を実FDで比較する。"""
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
FORMATS = ['unix', 'dos', 'mac']
CODECS = ['utf-8', 'latin1', 'cp932', 'sjis', 'euc-jp', 'utf-16le', 'utf-32be', 'iso-2022-jp']
CASES = [(b'A' * size + b'\n', 'utf-8', ff, bom)
         for size, ff, bom in itertools.product([8191, 8192, 16383, 140000], FORMATS, [False, True])]
assert len(CASES) == 24
CASES += [('abcdef日本語\n'.encode() * 3000, codec, ff, bom)
          for codec, ff, bom in itertools.product(CODECS, FORMATS, [False, True])]
assert len(CASES) == 72


def calls(path):
    result = []
    for line in path.read_text().splitlines():
        length, name = line.split('\t', 1)
        if not result or result[-1]['path'] != name:
            result.append({'path': name, 'lengths': []})
        result[-1]['lengths'].append(int(length))
    return result


rows = []
output = ROOT / 'target/filter-input-chunks-differential.json'
with tempfile.TemporaryDirectory(prefix='rv-input-chunks-') as directory:
    root = Path(directory)
    library = root / 'trace.so'
    subprocess.run(['cc', '-shared', '-fPIC', '-Wall', '-Wextra', '-Werror',
                    str(ROOT / 'crates/rust-vim/tests/support/filter_input_trace.c'),
                    '-ldl', '-o', str(library)], check=True)
    (root / 'got').mkdir()
    (root / 'saved').mkdir()
    for number, (data, *_) in enumerate(CASES):
        (root / str(number)).write_bytes(data)
    (root / 'cases').write_text(json.dumps([(codec, ff, bom) for _, codec, ff, bom in CASES]))
    (root / 'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol fsync nobackup nowritebackup shell=/bin/sh stmp
let g:tmp=tempname()
let $RV_TEST_NATIVE_FILTER_DIR=fnamemodify(g:tmp, ':h')
let $RV_TEST_NATIVE_FILTER_PID=getpid()
let cases=json_decode(join(readfile('cases'),"\n"))
let rows=[]
for n in range(len(cases))
 execute 'edit! ++enc=utf-8 ++ff=unix '.n
 let c=cases[n]
 execute 'setlocal nobin fenc='.c[0].' ff='.c[1].' '.(c[2] ? 'bomb' : 'nobomb')
 let options={'fenc':&fenc,'ff':&ff,'bomb':&bomb,'eol':&eol}
 let v:errmsg=''
 execute '%!tee got/'.n
 let failure=v:errmsg
 execute 'write! ++enc=utf-8 ++ff=unix saved/'.n
 call add(rows,{'error':failure,'save_error':v:errmsg,'options':options})
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
    native_trace = root / 'native-trace'
    subprocess.run([VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe'],
                   cwd=root, env={**os.environ, 'LD_PRELOAD': str(library),
                                  'RV_TEST_FILTER_WRITE_TRACE': str(native_trace)},
                   capture_output=True, timeout=90, check=True)
    native_rows = json.loads((root / 'result').read_text())
    native_calls = calls(native_trace)
    assert len(native_rows) == len(native_calls) == len(CASES)
    current = root / 'current'
    current.write_bytes(b'base\n')
    references = [((root / 'got' / str(number)).read_bytes(),
                   (root / 'saved' / str(number)).read_bytes()) for number in range(len(CASES))]
    for prepared in [True, False]:
        for number, (data, codec, ff, bom) in enumerate(CASES):
            assert not native_rows[number]['error'] and not native_rows[number]['save_error'], native_rows[number]
            capture, saved, trace = root / 'got' / str(number), root / 'saved' / str(number), root / 'trace'
            expected, expected_saved = references[number]
            capture.unlink(missing_ok=True)
            saved.unlink(missing_ok=True)
            trace.unlink(missing_ok=True)
            program = root / 'program'
            program.write_text(json.dumps({'source': str(root / str(number)), 'codec': native_rows[number]['options']['fenc'],
                                           'format': ff, 'bom': bom, 'command': 'tee ' + str(capture),
                                           'saved': str(saved), 'prepared': prepared}))
            stdout = subprocess.check_output([str(ROOT / 'target/debug/examples/filter-input-driver'), str(program)],
                                             cwd=root, env={**os.environ, 'LD_PRELOAD': str(library),
                                                            'RV_TEST_FILTER_WRITE_TRACE': str(trace)},
                                             text=True, timeout=15)
            state = json.loads(stdout.splitlines()[-1])
            actual_calls = calls(trace)
            assert len(actual_calls) == 1
            actual = capture.read_bytes()
            differences = []
            if actual != expected:
                differences.append('input_bytes')
            if saved.read_bytes() != expected_saved:
                differences.append('saved_bytes')
            if actual_calls[0]['lengths'] != native_calls[number]['lengths']:
                differences.append('write_boundaries')
            if (root / str(number)).read_bytes() != data or current.read_bytes() != b'base\n':
                differences.append('source_bytes')
            if Path(actual_calls[0]['path']).parent.exists():
                differences.append('private_directory')
            rows.append({'number': number, 'prepared': prepared, 'codec': codec, 'format': ff, 'bom': bom,
                         'source_len': len(data), 'source_sha256': hashlib.sha256(data).hexdigest(),
                         'native': native_calls[number], 'rust': actual_calls[0], 'state': state,
                         'native_len': len(expected), 'rust_len': len(actual),
                         'native_sha256': hashlib.sha256(expected).hexdigest(),
                         'rust_sha256': hashlib.sha256(actual).hexdigest(), 'differences': differences})
            output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows}))
            print(number, prepared, codec, ff, bom, differences, flush=True)

assert len(rows) == 144
assert not any(row['differences'] for row in rows), [(row['number'], row['differences']) for row in rows if row['differences']]
print('Filter input: 144 prepared/snapshot native write boundaries and bytes matched', flush=True)
