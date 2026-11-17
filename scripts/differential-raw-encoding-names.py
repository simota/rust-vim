#!/usr/bin/env python3
"""原byteの文字コード名をNativeの読込・保存・新規fileへ照合する。"""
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
OUTPUT = Path(os.environ.get('RV_RAW_ENCODING_OBSERVATIONS', ROOT / 'target/raw-encoding-names.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
VERSION = subprocess.check_output([str(VIM), '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ') and 'Included patches: 1-3995\n' in VERSION
NAMES = [bytes([value]) for value in range(128, 256)] + [
    b'utf-8', b'unknown', b'raw\xff', b'UTF8\xff', b'8bit-\xff', b'2byte-\xff',
    b'UTF8_\xff', b'8bit_UTF8\xff', b'2byte_UTF8\xff', b'MICROSOFT_CPUTF8\xff',
    b'ISO88591', 'ÿ'.encode(), 'utf8ÿ'.encode(),
]
assert len(NAMES) == 141
CASES = [(name, name, 'AあB\n'.encode()) for name in NAMES] + [(b'utf-8', b'ascii//translit', 'AÿB\n'.encode())]
SAVED = ['plain', 'explicit', 'forced']
COMMANDS = ['read', 'plain', 'explicit', 'forced', 'missing']
PROBE = """set enc=utf-8 nobackup nowritebackup nofsync
let v:errmsg=''
silent! execute readfile('read-command','b')[0]
call writefile([v:errmsg],'read-error','b')
call writefile([&fenc],'read-encoding','b')
call writefile(getline(1,'$'),'buffer','b')
let v:errmsg=''
silent! write plain
call writefile([v:errmsg],'plain-error','b')
let v:errmsg=''
silent! execute readfile('explicit-command','b')[0]
call writefile([v:errmsg],'explicit-error','b')
let v:errmsg=''
silent! execute readfile('forced-command','b')[0]
call writefile([v:errmsg],'forced-error','b')
let v:errmsg=''
silent! execute readfile('missing-command','b')[0]
call writefile([v:errmsg],'missing-error','b')
call writefile([&fenc],'missing-encoding','b')
qa!
"""


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


def run_driver(case, filename):
    result = subprocess.run([str(DRIVER), 'input', filename, '--commands'], cwd=case,
                            env=environment, capture_output=True, timeout=15)
    assert result.returncode == 0, (result.returncode, result.stderr)
    return json.loads(result.stdout)


fingerprints = {str(path): fingerprint(path) for path in [VIM, DRIVER, Path(__file__)]}
rows = []
try:
    with tempfile.TemporaryDirectory(prefix='rv-raw-encoding-') as directory:
        work = Path(directory)
        for locale in ['C', 'C.UTF-8']:
            environment = {**os.environ, 'LC_ALL': locale, 'LANGUAGE': 'C'}
            for index, (read_name, name, body) in enumerate(CASES):
                row = {'locale': locale, 'read_name': list(read_name), 'name': list(name), 'input': list(body)}
                rows.append(row)
                commands = [b'edit! ++enc=' + read_name + b' input', b'write plain',
                            b'write ++enc=' + name + b' explicit',
                            b'write! ++enc=' + name + b' forced',
                            b'edit! ++enc=' + name + b' missing']
                for side in ['native', 'rust']:
                    case = work / f'{locale}-{index}-{side}'
                    case.mkdir()
                    (case / 'input').write_bytes(body)
                    before = fingerprint(case / 'input')
                    if side == 'native':
                        for key, command in zip(COMMANDS, commands):
                            (case / (key + '-command')).write_bytes(command)
                        (case / 'probe.vim').write_text(PROBE)
                        result = subprocess.run([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE',
                                                 '-es', '-S', 'probe.vim'], cwd=case,
                                                env=environment, capture_output=True, timeout=15)
                        assert result.returncode == 0, (row, result.returncode, result.stderr)
                        row[side] = {key: list((case / key).read_bytes()) for key in
                                     ['read-encoding', 'missing-encoding', 'buffer'] +
                                     [key + '-error' for key in COMMANDS]}
                    else:
                        (case / 'program.json').write_text(json.dumps({
                            'commands': [], 'byte_commands': [list(command) for command in commands[:4]],
                            'observe_file_encoding_bytes': True}))
                        state = run_driver(case, 'program.json')
                        (case / 'missing.json').write_text(json.dumps({
                            'commands': [], 'byte_commands': [list(commands[4])],
                            'observe_file_encoding_bytes': True}))
                        missing = run_driver(case, 'missing.json')
                        row[side] = {'state': state, 'missing': missing}
                    row[side]['saved'] = {key: list((case / key).read_bytes())
                                         if (case / key).exists() else None for key in SAVED}
                    assert fingerprint(case / 'input') == before, row
                    assert not (case / 'missing').exists(), row
                native, rust = row['native'], row['rust']
                state, missing = rust['state'], rust['missing']
                assert native['saved'] == rust['saved'], row
                assert native['read-encoding'] == state['file_encoding_bytes'], row
                assert native['buffer'] == list(state['text'].encode()), row
                assert native['missing-encoding'] == missing['file_encoding_bytes'], row
                assert missing['text'] == '', row
                outputs = state['byte_command_output'] + missing['byte_command_output']
                for key, actual in zip(COMMANDS, outputs):
                    expected = bytes(native[key + '-error'])
                    actual = bytes(actual)
                    if expected:
                        assert actual == expected, row
                    else:
                        assert not re.search(rb'E[0-9]+:', actual), row
                row['matched'] = True
            print('Raw encoding names:', locale, len(CASES), 'matched', flush=True)
finally:
    OUTPUT.write_text(json.dumps({'fingerprints': fingerprints, 'vim_version': VERSION, 'rows': rows}))
    assert all(fingerprint(Path(path)) == expected for path, expected in fingerprints.items())
assert len(rows) == 284 and all(row['matched'] for row in rows)
