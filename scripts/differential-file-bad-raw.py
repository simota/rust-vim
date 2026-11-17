#!/usr/bin/env python3
"""++badの原byte128値と変換経路8条件を固定Vimの実読込・保存と比較する。"""
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VIM = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
DRIVER = Path(os.environ.get('RV_RAW_BAD_DRIVER', ROOT / 'target/debug/examples/ex-driver')).resolve()
OUTPUT = Path(os.environ.get('RV_RAW_BAD_OBSERVATIONS', ROOT / 'target/raw-bad-options.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
VERSION = subprocess.check_output([str(VIM), '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ') and 'Included patches: 1-3995\n' in VERSION


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


fingerprints = {str(f): fingerprint(f) for f in [VIM, DRIVER, Path(__file__)]}
cases = []
for byte in range(128, 256):
    accepted = byte < 192 or byte >= 254
    cases.append({'encoding': 'utf-8', 'byte': byte, 'source': list(b'A\x80B'),
                  'expected': [65, byte, 66] if accepted else list(b'base'), 'accepted': accepted})
for encoding, source, expected in [
    ('utf-8', b'A\x80B', [[65, 128, 66], [65, 255, 66]]),
    ('euc-jp', b'A\xffB', [[65, 128, 66], [65, 255, 66]]),
    ('cp932', b'A\x810B', [[65, 128, 48, 66], [65, 255, 48, 66]]),
    ('utf-16le', b'A\0B\xdcC\0', [[194, 128, 67], [195, 191, 67]]),
]:
    for byte, text in zip([128, 255], expected):
        cases.append({'encoding': encoding, 'byte': byte, 'source': list(source),
                      'expected': text, 'accepted': True})

rows = []
try:
    with tempfile.TemporaryDirectory(prefix='rv-raw-bad-options-') as directory:
        work = Path(directory)
        base = work / 'base'
        base.write_bytes(b'base')
        commands = []
        sources = {}
        for index, case in enumerate(cases):
            source = work / f'source-{index}'
            source.write_bytes(bytes(case['source']))
            sources[source] = fingerprint(source)
            commands.append(b'edit! ++enc=' + case['encoding'].encode() + b' ++bad='
                            + bytes([case['byte']]) + b' ' + os.fsencode(source))
        (work / 'commands').write_bytes(b'\n'.join(commands))
        (work / 'probe.vim').write_text('''set encoding=utf-8 nofixeol
let index=0
for command in readfile('commands','b')
 enew!
 call setline(1,'base')
 setlocal noeol nofixeol
 let v:errmsg=''
 silent! execute command
 call writefile([v:errmsg], 'error-'.index, 'b')
 call writefile(getline(1,'$'), 'text-'.index, 'b')
 setlocal nofixeol
 execute 'write! ++enc=utf-8 native-'.index
 let index+=1
endfor
qa!
''')
        native = subprocess.run([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es',
                                 '-S', 'probe.vim'], cwd=work, capture_output=True, timeout=120)
        assert native.returncode == 0, (native.returncode, native.stdout, native.stderr)
        for index, (case, command) in enumerate(zip(cases, commands)):
            target = work / f'rust-{index}'
            program = {'commands': ['set nofixeol'],
                       'byte_commands': [list(command), list(b'set nofixeol'),
                                         list(b'write! ++enc=utf-8 ' + os.fsencode(target))],
                       'observe_message': True, 'observe_file_options': True}
            (work / 'program.json').write_text(json.dumps(program))
            actual = subprocess.run([str(DRIVER), str(base), str(work / 'program.json'), '--commands'],
                                    cwd=ROOT, capture_output=True, timeout=10)
            assert actual.returncode == 0, (case, actual.stderr)
            state = json.loads(actual.stdout)
            native_error = (work / f'error-{index}').read_bytes()
            native_text = list((work / f'text-{index}').read_bytes())
            native_saved = list((work / f'native-{index}').read_bytes())
            saved = list(target.read_bytes()) if target.exists() else None
            read_error = bytes(state['byte_command_output'][0]).startswith(b'E474:')
            row = {**case, 'command': list(command), 'native_error': list(native_error),
                   'native_text': native_text, 'native_saved': native_saved,
                   'rust_state': state, 'rust_saved': saved,
                   'matched': (native_text == native_saved == saved == case['expected']
                               and bool(native_error) == read_error == (not case['accepted']))}
            rows.append(row)
            OUTPUT.write_text(json.dumps({'fingerprints': fingerprints, 'vim_version': VERSION, 'rows': rows}))
            assert all(fingerprint(path) == value for path, value in sources.items())
            assert base.read_bytes() == b'base'
finally:
    OUTPUT.write_text(json.dumps({'fingerprints': fingerprints, 'vim_version': VERSION, 'rows': rows}))
    assert all(fingerprint(Path(path)) == value for path, value in fingerprints.items())
assert len(rows) == 136
failures = [(r['encoding'], r['byte']) for r in rows if not r['matched']]
assert not failures, failures
print('Raw ++bad: 136 Native/ex-driver read/save observations matched', flush=True)
