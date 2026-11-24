#!/usr/bin/env python3
"""modifiableのscope、拒否時の全状態・診断・register・保存byteをVimへ照合する。"""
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
OUTPUT = Path(os.environ.get('RV_MODIFIABLE_OBSERVATIONS', ROOT / 'target/modifiable-option.json'))
STARTS = {'file': 'edit ++enc=utf-8 ++ff=unix body', 'single': 'edit ++enc=utf-8 ++ff=unix single',
          'empty': 'enew!', 'missing': 'edit missing', 'noeol': 'edit ++enc=utf-8 ++ff=unix noeol',
          'emptyline': 'edit ++enc=utf-8 ++ff=unix emptyline'}
SEQUENCES = {
    'scopes': ['setglobal noma', 'setlocal noma', 'setlocal ma', 'setlocal ma<', 'enew!', 'set ma&'],
    'aliases': ['set noma', 'set invma', 'set ma!', 'set ma&vi', 'set ma&vim', 'setlocal noma', 'setlocal ma<', 'set ma=1'],
    'metadata': ['set noma', 'set ff=dos', 'set fenc=latin1', 'set noeol', 'set bin', 'set mod', 'set nomod', 'setglobal ff=dos'],
    'normal': ['set noma', 'normal! iX\x1b', 'normal! aX\x1b', 'normal! oX\x1b', 'normal! x', 'normal! dd', 'normal! rZ', 'normal! J', 'normal! ~'],
    'case': ['set noma', 'normal! gUU', 'normal! guu', 'normal! g~iw', 'normal! .'],
    'operators': ['normal! yy', 'set noma', 'normal! j', 'normal! yy', 'normal! dd', 'normal! ccX\x1b', 'normal! p', 'set ma', 'normal! p'],
    'visual': ['set noma', 'normal! vly', 'normal! vld', 'normal! VcX\x1b', 'normal! vu'],
    'history': ['normal! A1\x1b', 'normal! A2\x1b', 'set noma', 'undo', 'normal! u', 'normal! \x12', 'earlier 1', 'later 1', '0undo', '1undo'],
    'ex-lines': ['set noma', '1delete', '1yank', '1copy 1', '1move 1', '99delete', '2,1delete', 'delete!'],
    'read': ['set noma', 'read other', 'read ++edit other', 'read ++bad other', 'read *.txt', '0read other', 'set ma', 'read other'],
    'substitute': ['%s/A/B/', 'undo', 'set noma', '%s/B/Z/', '%s/absent/Z/', 'set ma', '%s'],
    'fresh-substitute': ['set noma', '%s/A/Z/', 'set ma', '%s'],
    'count-join': ['set noma', '%s/A/Z/n', r'%s/\n//', r'%s/\n//n', 'set ma', '%s'],
    'global': ['set noma', 'global/A/delete', 'global/A/print', 'vglobal/A/delete'],
    'bar': ['set noma', 'delete | setglobal number', 'undo | setglobal number', 'read other " comment', 'delete   '],
    'all-reset': ['set noma', 'set all&', 'normal! x', 'setlocal noma', 'setlocal all&', 'normal! x'],
    'save': ['normal! A1\x1b', 'set noma', 'write! out', 'set mod', 'write! out', 'set nomod', 'write! out'],
    'reload': ['set noma', 'edit!', 'edit! other', 'enew!'],
}
CASES = [(start, name, [initial, *commands[:count]])
         for (start, initial), (name, commands) in itertools.product(STARTS.items(), SEQUENCES.items())
         for count in range(len(commands) + 1)]
CASES += [('file', 'raw-filename', [STARTS['file'].encode(), b'set noma', b'read raw\xff | set ma']),
          ('file', 'search-denial', [STARTS['file'], 'set noma', '/AB/delete | set ma']),
          ('file', 'search-failure', [STARTS['file'], 'set noma', '/absent/delete'])]
assert len(CASES) == 825
REGISTERS = ['"', 'a', '1', '-', '.', '/']
OPTIONS = ['ma', 'ff', 'fenc', 'eol', 'bin', 'mod', 'number']
FIELDS = ['seq_cur', 'seq_last', 'save_cur', 'save_last']


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


def error_lines(raw):
    return [list(line) for line in raw.split(b'\n') if re.match(rb'^E[0-9]+:', line)]


before = {str(f): fingerprint(f) for f in [VIM, DRIVER, Path(__file__)]}
rows = []
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
try:
    for index, (start, name, commands) in enumerate(CASES):
        commands = [c.encode() if isinstance(c, str) else c for c in commands]
        sides = {}
        with tempfile.TemporaryDirectory(prefix='rv-modifiable-') as directory:
            for side in ['native', 'rust']:
                case = Path(directory) / side
                case.mkdir()
                inputs = {'body': b'AB\nnext\n', 'single': b'AB\n', 'noeol': b'AB\nnext',
                          'emptyline': b'\n', 'other': b'XYZ\n'}
                for filename, value in inputs.items():
                    (case / filename).write_bytes(value)
                if side == 'native':
                    (case / 'commands').write_bytes(b'\n'.join(commands))
                    (case / 'probe').write_text('''set enc=utf-8 nofixeol fencs=utf-8 ffs=unix,dos
function! Bytes(value)
 let out=[]
 if !empty(a:value)
  for at in range(0,strlen(a:value)-1)
   call add(out,char2nr(strpart(a:value,at,1),1))
  endfor
 endif
 return out
endfunction
let errors=[]
let first_command=1
for c in readfile('commands','b')
 let err=''
 if c =~ '^normal' | let &ul=&ul | endif
 try
  execute c
 catch
  let err=matchstr(v:exception,'E[0-9]\\+:.*')
 endtry
 call add(errors,empty(err)?[]:[Bytes(err)])
 if first_command | call cursor(1,1) | let first_command=0 | endif
 if c =~ ' all&' | set nofixeol | endif
endfor
let points=[]
let first_line=1
for line in getline(1,'$')
 if !first_line | call add(points,10) | endif
 let first_line=0
 call extend(points,map(str2list(line,1),'v:val==10?0:v:val'))
endfor
let options={}
for opt in ['ma','ff','fenc','eol','bin','mod','number']
 let options[opt]={'local':eval('&l:'.opt),'global':eval('&g:'.opt)}
endfor
let registers={}
for r in ['"','a','1','-','.','/']
 let registers[r]=[Bytes(getreg(r)),getregtype(r)]
endfor
let marks={}
for m in ['[',']','.','^','<','>']
 let marks[m]=getpos("'".m)[1:2]
endfor
let t=undotree()
call writefile([json_encode({'points':points,'modified':&mod,'options':options,'registers':registers,'marks':marks,'cursor':getpos('.')[1:2],'errors':errors,'seq_cur':t.seq_cur,'seq_last':t.seq_last,'save_cur':t.save_cur,'save_last':t.save_last})],'state')
qa!
''')
                    result = subprocess.run([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '--not-a-term', '-S', 'probe'], cwd=case, env=dict(os.environ, HOME=str(case)), stdin=subprocess.DEVNULL, capture_output=True, timeout=15)
                    assert result.returncode == 0, (start, name, result.stderr)
                    actual = json.loads((case / 'state').read_bytes())
                    actual['modified'] = bool(actual['modified'])
                else:
                    program = {'commands': [], 'byte_commands': [list(c) for c in commands],
                               'byte_times': [1000] * len(commands), 'time_steps': {},
                               'observe_modified': True, 'observed_options': OPTIONS,
                               'observe_native_codepoints': True, 'observe_register_bytes': True}
                    (case / 'program').write_text(json.dumps(program))
                    result = subprocess.run([str(DRIVER), '', 'program', '--commands'], cwd=case, capture_output=True, timeout=15)
                    assert result.returncode == 0, (start, name, result.stderr)
                    state = json.loads(result.stdout)
                    actual = {'points': state['text'], 'modified': state['modified'], 'options': state['options'],
                              'registers': {r: state['register_bytes'][r] for r in REGISTERS},
                              'marks': {m: state['marks'][m] for m in ['[', ']', '.', '^', '<', '>']},
                              'cursor': state['cursor'], 'errors': [error_lines(bytes(o)) for o in state['byte_command_output']],
                              **{k: state['history'][k] for k in FIELDS}}
                for filename, value in inputs.items():
                    assert (case / filename).read_bytes() == value, (start, name, filename)
                actual['saved'] = list((case / 'out').read_bytes()) if (case / 'out').exists() else None
                sides[side] = actual
        rows.append({'start': start, 'name': name, 'commands': [list(c) for c in commands], **sides,
                     'matched': sides['native'] == sides['rust']})
        if (index + 1) % 100 == 0:
            print('Modifiable', index + 1, len(CASES), 'mismatches', sum(not r['matched'] for r in rows), flush=True)
    failures = [r for r in rows if not r['matched']]
    assert not failures, failures[:3]
finally:
    errors = [n for n, v in before.items() if fingerprint(Path(n)) != v]
    OUTPUT.write_text(json.dumps({'cases': len(rows), 'expected_cases': len(CASES), 'observations': rows,
                                  'integrity_errors': errors}, ensure_ascii=False, indent=2))
    assert not errors
print('Modifiable', len(rows), 'complete states/diagnostics/bytes matched', flush=True)
