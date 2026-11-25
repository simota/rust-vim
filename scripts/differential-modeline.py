#!/usr/bin/env python3
"""Compare modeline scanning, option ownership, and deferred file loading."""
from collections import Counter
import hashlib
from itertools import product
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VIM = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
DRIVER = ROOT / 'target/debug/examples/ex-driver'
OUTPUT = Path(os.environ.get('RV_MODELINE_OBSERVATIONS', ROOT / 'target/modeline-differential.json'))
OPTIONS = ['tw', 'wm', 'et', 'bin', 'nu', 'ml', 'mls', 'hi', 'ic', 'ts', 'nuw']
FORMS = [
    'vim: tw=11 et', 'vi:tw=11:et', 'ex: tw=11 et', ' ex: tw=11 et',
    '/* vim: set tw=11 et: */', '/* Vim: set tw=11 et: */', ' Vim: se tw=11 et:',
    ' vim: se tw=11 et:', ' Xvim: tw=11 et', ' vim800: tw=11 et',
    ' vim>800: tw=11 et', ' vim<800: tw=11 et', ' vim=802: tw=11 et',
    ' vim: nomodeline:tw=11:et', ' vim: set tw=11 et', ' vim: set tw=-1 et:',
    ' vim: tw=11:noet', ' vim: tw=11:set et:', ' vim: set nu tw=11 et:',
]
SETUPS = [
    'set modeline', 'set nomodeline', 'set modeline modelines=0', 'set modeline modelines=1',
    'set modeline bin', 'set modeline bin modeline',
]
FIXTURES = [
    ('vim: tw=11 et number\nlast\n', 'vim: tw=33 noet\nextra\n'),
    ('first\nvim: tw=17 et number\n', 'vim: tw=33 noet\nextra\n'),
    ('vim: nomodeline:tw=11:number\nvim: tw=17 et\n', 'extra\n'),
]
STARTUP = [
    ['normal! iX\x1b'], ['normal! OX\x1b'], ['normal! oX\x1b'],
    ['normal! ivim: tw=29\x1b'], ['let @a="X"', 'normal! "ap'], ['read extra'], ['s/^/X/'],
]
EDIT = [
    ['edit body', 'setlocal tw=22 nonumber', 'edit body'],
    ['edit body', 'setlocal tw=22 nonumber', 'edit! body'],
    ['edit body', 'setlocal tw=22 nonumber', 'edit extra', 'edit body'],
    ['edit +setlocal\\ tw=25 body'], ['edit! body | setlocal tw=25'],
    ['edit forbidden', 'setlocal tw=25'], ['edit forbidden | setlocal tw=25'],
    ['edit +setlocal\\ tw=25 forbidden'],
]
MODELINE_POLICY_OPTIONS = [
    'laststatus', 'wildmenu', 'wildmode', 'warn', 'autowrite', 'autowriteall',
    'paste', 'pastetoggle', 'numberwidth', 'ruler', 'tabstop', 'shortmess',
    'showmode', 'fileignorecase', 'cpoptions', 'gdefault', 'edcompatible', 'magic',
    'viminfo', 'viminfofile', 'shell', 'shellredir', 'shellquote', 'shellxquote',
    'shellxescape', 'shellcmdflag',
]
PROBE = r'''
let errors=[]
for cmd in readfile('commands', 'b')
  try
    execute cmd
  catch
    call add(errors, matchstr(v:exception, 'E\d\+: .*'))
  endtry
endfor
let values={}
for option in ['tw','wm','et','bin','nu','ml','mls','hi','ic','ts','nuw']
  let values[option] = {'local': eval('&l:'.option), 'global': eval('&g:'.option)}
endfor
let state = {'errors': errors, 'text': getline(1,'$'), 'options': values}
call writefile([json_encode(state)], 'state')
qa!
'''


def cases():
    for form in FORMS:
        for lines in [
            [form], ['alpha'] * 5 + [form] + ['omega'] * 5, ['alpha'] * 10 + [form],
            [form, 'vim: tw=23'], [form] + ['alpha'] * 10 + ['vim: tw=23'],
        ]:
            yield 'modeline', '\n'.join(lines) + '\n', '', ['set modeline', 'edit body']
    for form, setup, commands in product(FORMS[:6], SETUPS, [
        ['edit body'], ['edit ++bin body'], ['edit body', 'edit! ++nobin body'], ['read body'],
    ]):
        yield 'modeline', form + '\nvim: wm=8\n', '', [setup, *commands]
    for (body, extra), commands in product(FIXTURES, STARTUP):
        yield 'startup', body, extra, ['set modeline modelines=1', *commands]
    for (body, extra), commands in product(FIXTURES, EDIT):
        yield 'reload', body, extra, ['set modeline modelines=5', *commands]
    for body in ['vim: tw=11:shell?:et\n', 'vim: all&:et\n',
                 'vim: tw\\:14:set et:\n', 'vim: set hi=11 ic:\n']:
        yield 'set', body, '', ['set modeline', 'edit body']
    for name in MODELINE_POLICY_OPTIONS:
        yield 'policy', f'vim: set {name}?:\nlast\n', '', ['set modeline', 'edit body']
    layout = 'vim: set ts=4 nuw=7 et:\nlast\n'
    setup = 'set modeline ts=6 nuw=5'
    for commands in (
        ['edit body'], ['read body'],
        ['edit body', 'setlocal ts=3 nuw=2', 'edit! body'],
    ):
        yield 'layout', layout, '', [setup, *commands]
    yield 'startup', layout, '', [setup, 'normal! iX\x1b']
    yield 'layout', 'vim: set ts=0 nuw=7:\nlast\n', '', [setup, 'edit body']
    yield 'layout', 'vim: set ts=4 nuw=0:\nlast\n', '', [setup, 'edit body']


def run_native(case, commands, startup):
    (case / 'commands').write_bytes(b'' if startup else b'\n'.join(commands))
    base = [str(VIM), '-N', '-n', '-i', 'NONE']
    if startup:
        (case / 'startup').write_bytes(b'\n'.join(commands) + b'\n')
        args = [*base, '-u', 'startup', '-es', '-S', 'probe', 'body']
    else:
        args = [*base, '-u', 'NONE', '--not-a-term', '-S', 'probe']
    subprocess.run(args, cwd=case, env=dict(os.environ, HOME=str(case)), stdin=subprocess.DEVNULL,
                   capture_output=True, check=True, timeout=15)
    return json.loads((case / 'state').read_bytes())


def run_rust(case, commands, startup):
    registers = []
    if b'let @a="X"' in commands:
        commands = [c for c in commands if c != b'let @a="X"']
        registers = [['a', 'X', 'v']]
    program = {'commands': [], 'byte_commands': [list(c) for c in commands],
               'byte_times': [1000] * len(commands), 'time_steps': {},
               'defer_startup_argument': startup, 'registers': registers,
               'observed_options': OPTIONS, 'observe_native_text': True}
    (case / 'program').write_text(json.dumps(program))
    result = subprocess.run([str(DRIVER), 'body' if startup else '', 'program', '--commands'],
                            cwd=case, capture_output=True, check=True, timeout=15)
    state = json.loads(result.stdout)
    errors = [line.decode() for data in state['byte_command_output'] for line in bytes(data).splitlines()
              if line.startswith(b'E') and b':' in line]
    return {'text': state['text'].split('\n'), 'options': state['options'], 'errors': errors}


def main():
    files = [VIM, DRIVER, Path(__file__)]
    fingerprints = {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in files}
    observations = []
    with tempfile.TemporaryDirectory(prefix='rv-modelines-') as directory:
        case = Path(directory)
        (case / 'probe').write_text(PROBE)
        (case / 'forbidden').write_text('vim: tw=-1 et\nvim: tw=31\n')
        for group, body, extra, commands in cases():
            inputs = {'body': body.encode(), 'extra': extra.encode()}
            for name, data in inputs.items():
                (case / name).write_bytes(data)
            encoded = [c.encode() for c in commands]
            native = run_native(case, encoded, group == 'startup')
            rust = run_rust(case, encoded, group == 'startup')
            native['errors'] = [e.rstrip() for e in native['errors']]
            rust['errors'] = [e.rstrip() for e in rust['errors']]
            observations.append({'group': group, 'inputs': inputs['body'].decode(), 'commands': commands,
                                 'native': native, 'actual': rust, 'matched': native == rust})
            assert all((case / name).read_bytes() == data for name, data in inputs.items())
    assert fingerprints == {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in files}
    assert Counter(row['group'] for row in observations) == {
        'modeline': 239, 'startup': 22, 'reload': 24, 'set': 4, 'policy': 26, 'layout': 5,
    }
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps({'inputs': fingerprints, 'observations': observations}, ensure_ascii=False, indent=2))
    differences = [row for row in observations if not row['matched']]
    assert not differences, differences[:3]
    print(f'Modelines: {len(observations)} states matched Vim')


if __name__ == '__main__':
    main()
