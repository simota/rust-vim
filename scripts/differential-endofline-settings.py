#!/usr/bin/env python3
"""endoflineのlocal/global設定・保存・リセットをVimへ照合する。"""
from pathlib import Path
import hashlib
import itertools
import json
import os
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VIM = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
DRIVER = ROOT / 'target/debug/examples/ex-driver'
OUTPUT = Path(os.environ.get('RV_ENDOFLINE_OBSERVATIONS', ROOT / 'target/endofline-settings.json'))
COMMANDS = ['setglobal noeol', 'setlocal eol', 'set noeol', 'set eol', 'set eol!', 'set eol&', 'setglobal noeol', 'enew!']


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


def errors(message):
    return re.findall(r'(?m)^E[0-9]+:', message)


before = {str(path): fingerprint(path) for path in [VIM, DRIVER, Path(__file__)]}
rows = []
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
try:
    for format_name, terminated, binary, count in itertools.product(['unix', 'dos', 'mac'], [False, True], [False, True], range(len(COMMANDS) + 1)):
        ending = {'unix': b'\n', 'dos': b'\r\n', 'mac': b'\r'}[format_name]
        body = b'AB' + (ending if terminated else b'')
        commands = ['edit! ++ff=' + format_name + (' ++bin' if binary else '') + ' body', *COMMANDS[:count], 'write! out']
        sides = {}
        with tempfile.TemporaryDirectory(prefix='rv-endofline-settings-') as directory:
            for side in ['native', 'rust']:
                case = Path(directory) / side
                case.mkdir()
                (case / 'body').write_bytes(body)
                if side == 'native':
                    (case / 'commands').write_text('\n'.join(commands))
                    (case / 'probe').write_text("""set enc=utf-8 nofixeol fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos
let errors=[]
for command in readfile('commands','b')
 let v:errmsg=''
 silent! execute command
 call add(errors,v:errmsg)
endfor
let points=[]
let first=1
for line in getline(1,'$')
 if !first | call add(points,10) | endif
 let first=0
 call extend(points,map(str2list(line,1),'v:val==10 ? 0 : v:val'))
endfor
call writefile([json_encode({'ff':&ff,'eol':&eol,'global_eol':&g:eol,'modified':&modified,'points':points,'errors':errors})],'state')
qa!
""")
                    result = subprocess.run([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe'], cwd=case, capture_output=True, timeout=15)
                    assert result.returncode == 0, (commands, side, result.stderr)
                    actual = json.loads((case / 'state').read_bytes())
                    actual['modified'] = bool(actual['modified'])
                    actual['errors'] = [errors(message) for message in actual['errors']]
                else:
                    (case / 'program').write_text(json.dumps({'commands': [], 'byte_commands': [list(c.encode()) for c in commands], 'observe_file_options': True, 'observe_native_codepoints': True, 'observe_modified': True, 'observed_options': ['eol']}))
                    result = subprocess.run([str(DRIVER), '', 'program', '--commands'], cwd=case, capture_output=True, timeout=15)
                    assert result.returncode == 0, (commands, side, result.stderr)
                    state = json.loads(result.stdout)
                    actual = {'ff': state['file_options']['ff'], 'eol': state['file_options']['eol'], 'global_eol': state['options']['eol']['global'], 'modified': state['modified'], 'points': state['text'], 'errors': [errors(bytes(message).decode(errors='replace')) for message in state['byte_command_output']]}
                    assert state['options']['eol']['local'] == actual['eol'], (commands, state)
                assert (case / 'body').read_bytes() == body, (commands, side, 'source changed')
                actual['saved'] = list((case / 'out').read_bytes())
                sides[side] = actual
        rows.append({'format': format_name, 'terminated': terminated, 'binary': binary, 'commands': commands, **sides, 'matched': sides['native'] == sides['rust']})
    failures = [row for row in rows if not row['matched']]
    assert len(rows) == 108
    assert not failures, failures[:12]
finally:
    integrity_errors = [name for name, value in before.items() if fingerprint(Path(name)) != value]
    OUTPUT.write_text(json.dumps({'cases': len(rows), 'expected_cases': 108, 'observations': rows, 'integrity_errors': integrity_errors}, ensure_ascii=False, indent=2))
    assert not integrity_errors, integrity_errors
print('Endofline settings', len(rows), 'matched', flush=True)
