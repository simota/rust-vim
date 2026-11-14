#!/usr/bin/env python3
"""readonlyの読込/再読込/追加読込とlocal/global所有を固定Vimへ比較する。"""
import hashlib
import itertools
import json
import shutil
import subprocess
import tempfile
from pathlib import Path

vim = Path(shutil.which('vim'))
assert subprocess.check_output([str(vim), '--version'], text=True).splitlines()[1] == 'Included patches: 1-3995'
setups = ['', 'set ro', 'setlocal ro', 'setglobal ro', 'set noro', 'setlocal noro', 'setglobal noro']
cases = [{'case': list(case)} for case in itertools.product(setups, ['rw', 'ro', 'missing'], ['edit!', 'read', 'read ++edit'])]
cases += [{'reload': [name, setting]} for name, setting in itertools.product(['rw', 'ro'], ['ro', 'noro'])]
assert len(cases) == 67
cases += [{'case': list(case)} for case in itertools.product(setups, ['owner-ro', 'link-ro'], ['edit!', 'read', 'read ++edit'])]
rows = []
failures = []
with tempfile.TemporaryDirectory(prefix='rv-readonly-diff-') as directory:
    root = Path(directory)
    for name, data, mode in [('current', b'current\n', 0o644), ('rw', b'target\n', 0o644), ('ro', b'target\n', 0o444), ('owner-ro', b'target\n', 0o464)]:
        path = root / name
        path.write_bytes(data)
        path.chmod(mode)
    (root / 'link-ro').symlink_to('ro')
    (root / 'cases').write_text(json.dumps(cases))
    (root / 'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 nofsync nobackup nowritebackup
let rows=[]
for c in json_decode(join(readfile('cases'),"\n"))
 silent! %bwipeout!
 set noro
 if has_key(c,'reload')
  execute 'silent edit '.c.reload[0]
  execute 'setlocal '.c.reload[1]
  let command='edit!'
 else
  silent edit current
  if c.case[0]!=''|execute c.case[0]|endif
  let command=c.case[2].' '.c.case[1]
 endif
 let before=[&ro,&g:ro]
 let v:errmsg=''
 redir => output
 silent! execute 'unsilent '.command
 redir END
 call add(rows,{'input':c,'before':before,'after':[&ro,&g:ro],'error':v:errmsg,'output':output,'lines':getline(1,'$')})
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
    native = subprocess.run([str(vim), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe'], cwd=root, capture_output=True, timeout=60)
    assert native.returncode == 0, native.stderr
    references = json.loads((root / 'result').read_text())
    assert len(references) == len(cases) == 109

    def observe(commands):
        program = root / 'program'
        program.write_text(json.dumps({'commands': commands, 'observed_options': ['ro'], 'observe_message': True}))
        return json.loads(subprocess.check_output(['target/debug/examples/ex-driver', str(root / 'current'), str(program), '--commands'], text=True))

    for reference in references:
        case = reference['input']
        if 'reload' in case:
            name, setting = case['reload']
            preparation = ['edit! ' + str(root / name), 'setlocal ' + setting]
            command = 'edit!'
        else:
            setup, name, verb = case['case']
            preparation = [setup] if setup else []
            command = verb + ' ' + str(root / name)
        before = observe(preparation)
        actual = observe(preparation + [command])
        expected_text = '\n'.join(reference['lines'])
        native_message = reference['output'].splitlines()[-1]
        if reference['error']:
            assert native_message == reference['error']
            suffix = 'file ' + name
            assert native_message.endswith(suffix)
            expected_message = native_message[:-len(name)] + str(root / name)
        else:
            prefix = '"' + name + '"'
            assert native_message.startswith(prefix)
            expected_message = '"' + str(root / name) + '"' + native_message[len(prefix):]
        values = lambda state: [state['options']['ro']['local'], state['options']['ro']['global']]
        matched = (values(before) == reference['before'] and values(actual) == reference['after']
                   and actual['text'] == expected_text and actual['message'] == expected_message
                   and (root / 'current').read_bytes() == b'current\n'
                   and all((root / name).read_bytes() == b'target\n' for name in ['rw', 'ro', 'owner-ro', 'link-ro']))
        row = {'native': reference, 'rust_before': before, 'rust': actual, 'matched': matched}
        rows.append(row)
        if not matched:
            failures.append(row)
Path('/tmp/rust-vim-file-readonly-differential.json').write_text(json.dumps({
    'reference': str(vim.resolve()), 'sha256': hashlib.sha256(vim.read_bytes()).hexdigest(),
    'observed': len(rows), 'observations': rows, 'failures': failures,
}, ensure_ascii=False))
print('Readonly file access:', len(rows), 'observations, failures', len(failures))
assert len(rows) == 109 and not failures
