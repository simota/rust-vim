#!/usr/bin/env python3
"""modifiedのscope、metadata、undo/redoと通常保存をVimへ照合する。"""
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
OUTPUT = Path(os.environ.get('RV_MODIFIED_OBSERVATIONS', ROOT / 'target/modified-option.json'))
STARTS = {'file': 'edit ++enc=utf-8 ++ff=unix body', 'empty': 'enew!',
          'missing': 'edit missing', 'noeol': 'edit ++enc=utf-8 ++ff=unix noeol'}
SEQUENCES = {
    'flag': ['set mod', 'set nomodified', 'set invmod', 'set mod&', 'set mod!'],
    'undo-clean': ['normal! A1\x1b', 'set nomodified', 'undo', 'redo', 'set nomodified'],
    'edit-after-clean': ['normal! A1\x1b', 'set nomodified', 'normal! A2\x1b', 'undo', 'undo', 'redo', 'redo'],
    'force-after-clean': ['normal! A1\x1b', 'set nomodified', 'set mod', 'undo', 'redo', 'set nomodified'],
    'ff': ['set ff=dos', 'set nomodified', 'set ff=unix', 'set ff=dos', 'set mod', 'set nomodified'],
    'fenc': ['set fenc=latin1', 'set nomodified', 'set fenc=utf-8', 'set fenc=latin1', 'set nomodified'],
    'eol': ['set noeol', 'set nomodified', 'set eol', 'set noeol', 'set nomodified'],
    'scopes': ['setglobal mod', 'setlocal mod<', 'setlocal nomod', 'setlocal mod<', 'enew!', 'set mod&vi'],
    'write-copy': ['normal! A1\x1b', 'set nomodified', 'normal! A2\x1b', 'write! out', 'undo', 'redo'],
    'all-reset': ['normal! A1\x1b', 'set all&', 'set mod?'],
    'all-reset-local': ['normal! A1\x1b', 'setlocal all&', 'set mod?'],
    'all-reset-global': ['normal! A1\x1b', 'setglobal all&', 'set mod?'],
    'aliases-errors': ['set mod', 'set mod=1 ff=mac', 'set nomod', 'set invmod=0', 'setlocal nomod<', 'set mod?', 'setglobal mod?'],
}
CASES = [(start, name, [initial, *commands[:count]])
         for (start, initial), (name, commands) in itertools.product(STARTS.items(), SEQUENCES.items())
         for count in range(len(commands) + 1)]
assert len(CASES) == 320
CASES += [
    (start, f'bulk-{option}-{scope}-{clear}',
     [initial, change, *(['set nomodified'] if clear else []), scope + ' all&', 'set mod?'])
    for start, initial in STARTS.items()
    for option, change in [('ff', 'set ff=dos'), ('fenc', 'set fenc=latin1'), ('eol', 'set noeol')]
    for scope in ['set', 'setlocal', 'setglobal']
    for clear in [False, True]
]
assert len(CASES) == 392


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


def errors(message):
    return re.findall(r'(?m)^E[0-9]+:', message)


before = {str(f): fingerprint(f) for f in [VIM, DRIVER, Path(__file__)]}
rows = []
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
try:
    for start, name, commands in CASES:
        sides = {}
        with tempfile.TemporaryDirectory(prefix='rv-modified-option-') as directory:
            for side in ['native', 'rust']:
                case = Path(directory) / side
                case.mkdir()
                inputs = {'body': b'AB\n', 'noeol': b'AB'}
                for filename, value in inputs.items():
                    (case / filename).write_bytes(value)
                if side == 'native':
                    (case / 'commands').write_text('\n'.join(commands))
                    (case / 'probe').write_text("""set enc=utf-8 nofixeol fencs=utf-8 ffs=unix,dos
let errors=[]
for c in readfile('commands','b')
 let v:errmsg=''
 " Match the completed command boundaries used by the driver and actual PTY input.
 if c =~ '^normal' | let &ul=&ul | endif
 silent! execute c
 call add(errors,v:errmsg)
 " all& also resets fixeol. Preserve the final-newline policy of docs/design.md.
 if c =~ ' all&' | set nofixeol | endif
endfor
let points=[]
let first=1
for line in getline(1,'$')
 if !first | call add(points,10) | endif
 let first=0
 call extend(points,map(str2list(line,1),'v:val==10 ? 0 : v:val'))
endfor
let t=undotree()
call writefile([json_encode({'modified':&modified,'global_modified':&g:modified,'ff':&ff,'fenc':&fenc,'eol':&eol,'points':points,'seq_cur':t.seq_cur,'seq_last':t.seq_last,'save_cur':t.save_cur,'save_last':t.save_last,'errors':errors})],'state')
qa!
""")
                    result = subprocess.run([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe'], cwd=case, env=dict(os.environ, HOME=str(case)), capture_output=True, timeout=15)
                    assert result.returncode == 0, (start, name, commands, result.stderr)
                    actual = json.loads((case / 'state').read_bytes())
                    actual['modified'] = bool(actual['modified'])
                    actual['errors'] = [errors(value) for value in actual['errors']]
                else:
                    adapted = ['normal! \x12' if c == 'redo' else c for c in commands]
                    program = {'commands': [], 'byte_commands': [list(c.encode()) for c in adapted],
                               'observe_modified': True, 'observe_file_options': True,
                               'observe_native_codepoints': True, 'observed_options': ['mod'], 'time_steps': {}}
                    (case / 'program').write_text(json.dumps(program))
                    result = subprocess.run([str(DRIVER), '', 'program', '--commands'], cwd=case, capture_output=True, timeout=15)
                    assert result.returncode == 0, (start, name, commands, result.stderr)
                    state = json.loads(result.stdout)
                    actual = {'modified': state['modified'], 'global_modified': state['options']['mod']['global'],
                              **{k: state['file_options'][k] for k in ['ff', 'fenc', 'eol']},
                              'points': state['text'], **{k: state['history'][k] for k in ['seq_cur', 'seq_last', 'save_cur', 'save_last']},
                              'errors': [errors(bytes(value).decode(errors='replace')) for value in state['byte_command_output']]}
                    assert state['options']['mod']['local'] == int(actual['modified']), (commands, state)
                for filename, value in inputs.items():
                    assert (case / filename).read_bytes() == value, (commands, side, 'source changed')
                actual['saved'] = list((case / 'out').read_bytes()) if (case / 'out').exists() else None
                sides[side] = actual
        rows.append({'start': start, 'name': name, 'commands': commands, **sides, 'matched': sides['native'] == sides['rust']})
    failures = [r for r in rows if not r['matched']]
    assert not failures, failures[:8]
finally:
    integrity_errors = [n for n, v in before.items() if fingerprint(Path(n)) != v]
    OUTPUT.write_text(json.dumps({'cases': len(rows), 'expected_cases': len(CASES), 'observations': rows, 'integrity_errors': integrity_errors}, ensure_ascii=False, indent=2))
    assert not integrity_errors, integrity_errors
print('Modified option', len(rows), 'states matched', flush=True)
