#!/usr/bin/env python3
"""undoのOTHER番地・count・拒否時の診断/履歴/後続処理を固定Vimへ照合する。"""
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
OUTPUT = Path(os.environ.get('RV_UNDO_PREFIX_OBSERVATIONS', ROOT / 'target/undo-prefix.json'))
COMMANDS = [
    'undo',
    '0undo',
    '1undo',
    '2undo',
    '4undo',
    '5undo',
    '99undo',
    '.undo',
    '$undo',
    '+1undo',
    '-1undo',
    "'aundo",
    '/AB/undo',
    '?AB?undo',
    '%undo',
    '1,2undo',
    '2;1undo',
    '1undo 2',
    '2undo 1',
    '1,2undo 3',
    'undo 1',
    'undo 2',
    '0,1undo',
    '2,1undo',
    '2,1undo 3',
    '5,1undo',
    '1,99undo',
    '99,1undo',
    '-2undo',
    '0,-1undo',
    '%undo 2',
    '/AB/undo!',
    "'aundo!",
    '2,1undo!',
    'undo +1',
    'undo -1',
    'undo 1 2',
    'undo 0',
    'undo 0002',
    'undo 2x',
    'undo 2 x',
    'undo 0x2',
    '1,2undo 1',
    '1,2undo bad',
    '1,2undo 0',
    '-2undo 3',
    '2,1undo 3 | set nu',
    'undo bad | set nu',
    'undo 2 x | set nu',
    'undo 2x " comment',
    "undo 1'2",
    "undo 1'0",
    "undo 1'",
    "undo 1''2",
    'undo 1_2',
    'undo0002',
]
COMMANDS += ['2undo | set nu', '1,2undo 1 | set nu', '0undo | set nu']
COMMANDS += [b'undo! | set nu', b'undo 2\xff', b'undo 2\xff | set nu', b'undo \xc0\xb1',
             b'undo 2\xc0\xa0x', b'/\xff/undo', b'undo 2\xe0\x80\xb1', b'undo 2\t\xff " comment']
CASES = [(modifiable, command) for modifiable in [True, False] for command in COMMANDS]
assert len(CASES) == 134


def signature(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


names = subprocess.check_output(['git', 'ls-files', '--cached', '--others', '--exclude-standard', '-z'], cwd=ROOT).decode().split('\0')
before = {str(ROOT / name): signature(ROOT / name) for name in names if name and not name.startswith('docs/')}
before.update({str(path): signature(path) for path in [VIM, DRIVER]})
rows = []
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix='rv-undo-prefix-') as directory:
        for index, (modifiable, command) in enumerate(CASES):
            case = Path(directory) / str(index)
            case.mkdir()
            (case / 'body').write_bytes(b'AB\n')
            command_bytes = command.encode() if isinstance(command, str) else command
            commands = [b'edit body', *[b'normal! A' + str(n).encode() + b'\x1b' for n in range(1, 5)]]
            if not modifiable:
                commands.append(b'set noma')
            commands.append(command_bytes)
            (case / 'commands').write_bytes(b'\n'.join(commands))
            (case / 'probe').write_text('''set nofixeol
function! Bytes(text)
 if empty(a:text) | return [] | endif
 return map(range(strlen(a:text)), 'char2nr(strpart(a:text,v:val,1),1)')
endfunction
let errors=[]
for c in readfile('commands','b')
 if c =~ '^normal' | let &ul=&ul | endif
 try
  execute c
 catch
  call add(errors,Bytes(matchstr(v:exception,'E[0-9]\\+:.*')))
 endtry
endfor
let t=undotree()
let options={'ma':{'local':&l:ma,'global':&g:ma},'number':{'local':&l:nu,'global':&g:nu}}
call writefile([json_encode({'text':join(getline(1,'$'),"\\n"),'cursor':getpos('.')[1:2],'search':getreg('/'),'seq_cur':t.seq_cur,'seq_last':t.seq_last,'save_cur':t.save_cur,'save_last':t.save_last,'errors':errors,'options':options})],'state')
qa!
''')
            result = subprocess.run([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '--not-a-term', '-S', 'probe'], cwd=case, stdin=subprocess.DEVNULL, capture_output=True, timeout=15)
            assert result.returncode == 0, (index, result.stderr)
            native = json.loads((case / 'state').read_bytes())
            program = {'commands': [], 'byte_commands': [list(c) for c in commands],
                       'byte_times': [1000] * len(commands), 'time_steps': {},
                       'observe_native_text': True, 'observed_options': ['ma', 'number']}
            (case / 'program').write_text(json.dumps(program))
            result = subprocess.run([str(DRIVER), '', 'program', '--commands'], cwd=case, capture_output=True, timeout=15)
            assert result.returncode == 0, (index, result.stderr)
            rust = json.loads(result.stdout)
            actual = {'text': rust['text'], 'cursor': rust['cursor'], 'search': rust['registers']['/'][0],
                      'options': rust['options'], **{name: rust['history'][name] for name in ['seq_cur', 'seq_last', 'save_cur', 'save_last']},
                      'errors': [list(line) for value in rust['byte_command_output'] for line in bytes(value).split(b'\n') if re.match(rb'^E[0-9]+:', line)]}
            rows.append({'modifiable': modifiable, 'command': command if isinstance(command, str) else None,
                         'command_bytes': list(command_bytes), 'native': native, 'rust': rust,
                         'actual': actual, 'matched': native == actual})
            assert (case / 'body').read_bytes() == b'AB\n'
finally:
    errors = [name for name, value in before.items() if signature(Path(name)) != value]
    OUTPUT.write_text(json.dumps({'cases': len(rows), 'expected_cases': len(CASES), 'observations': rows,
                                 'inputs': before, 'integrity_errors': errors}, ensure_ascii=False, indent=2))
    assert not errors, errors
failures = [row for row in rows if not row['matched']]
assert len(rows) == len(CASES) and not failures, failures[:3]
print('Undo prefix', len(rows), 'complete states/diagnostics/options matched')
