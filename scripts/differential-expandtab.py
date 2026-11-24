#!/usr/bin/env python3
"""expandtabとbinaryの本文、カーソル、設定値、挿入レジスタを比較する。"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VIM = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
DRIVER = ROOT / 'target/debug/examples/ex-driver'
OUTPUT = Path(os.environ.get('RV_EXPANDTAB_OBSERVATIONS', ROOT / 'target/expandtab-differential.json'))
FIXTURES = {
    'ascii': b'AB\nnext\n',
    'unicode': '日本e\u0301\tX\n次\n'.encode(),
    'empty': b'',
}
SEQUENCES = {
    'scopes': ['set et', 'setlocal noet', 'setglobal et', 'setlocal et<', 'enew!', 'set et&'],
    'tabs': ['set et', 'normal! i\t\x1b', 'normal! .', 'set noet', 'normal! .'],
    'positions': ['set et', 'normal! A\t\x1b', 'normal! 0i\t\x1b', 'normal! G$a\t\x1b'],
    'literal': ['set et', 'normal! i\x16\t\x1b'],
    'backspace': ['set et', 'normal! i\t\x08\x1b'],
    'binary': ['set et', 'set bin', 'set et', 'set bin', 'set nobin', 'set et', 'setlocal bin', 'setglobal noet', 'setglobal bin', 'setglobal nobin', 'setlocal nobin'],
    'global-binary': ['setlocal et', 'setglobal et', 'setglobal bin', 'enew!', 'setlocal nobin', 'setglobal nobin'],
    'reset': ['set et', 'set bin', 'set all&', 'set nobin'],
    'readonly': ['set noma', 'set et', 'set bin', 'set nobin'],
    'reload': ['set et', 'edit! ++bin body', 'set nobin', 'set et', 'edit! ++nobin body'],
}

PROBE = r'''
set nofixeol
for command in readfile('commands', 'b')
  if command =~ '^normal' | let &ul = &ul | endif
  execute command
endfor
let options = {}
for option in ['et', 'bin']
  let options[option] = {'local': eval('&l:'.option), 'global': eval('&g:'.option)}
endfor
let value = getreg('.')
let bytes = empty(value) ? [] : map(range(strlen(value)), 'char2nr(strpart(value, v:val, 1), 1)')
let state = {'text': join(getline(1, '$'), "\n"), 'cursor': getpos('.')[1:2],
      \ 'options': options, 'last_insert': [bytes, getregtype('.')]}
call writefile([json_encode(state)], 'state')
qa!
'''


def native_state(case, commands):
    (case / 'commands').write_bytes(b'\n'.join(commands))
    (case / 'probe').write_text(PROBE)
    subprocess.run([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '--not-a-term', '-S', 'probe'],
                   cwd=case, env=dict(os.environ, HOME=str(case)), stdin=subprocess.DEVNULL,
                   capture_output=True, timeout=15, check=True)
    return json.loads((case / 'state').read_bytes())


def rust_state(case, commands):
    program = {'commands': [], 'byte_commands': [list(command) for command in commands],
               'byte_times': [1000] * len(commands), 'time_steps': {}, 'observe_native_text': True,
               'observed_options': ['et', 'bin'], 'observe_register_bytes': True}
    (case / 'program').write_text(json.dumps(program))
    result = subprocess.run([str(DRIVER), '', 'program', '--commands'], cwd=case,
                            capture_output=True, timeout=15, check=True)
    state = json.loads(result.stdout)
    return {'text': state['text'], 'cursor': state['cursor'],
            'options': state['options'], 'last_insert': state['register_bytes']['.']}


def fingerprint(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def cases():
    for profile, data in FIXTURES.items():
        for name, sequence in SEQUENCES.items():
            for count in range(len(sequence) + 1):
                yield profile, data, name, ['edit body', *sequence[:count]]
    for key in ['Up', 'Right', 'F2', 'S-Tab', 'Del', 'Home', 'PageUp', 'C-Left', 'C-S-V', 'C-BS', 'BS']:
        sequence = ['edit body', f'inoremap Q <C-V><{key}>X<Esc>', 'normal iQ']
        yield 'empty', FIXTURES['empty'], f'quote-{key}', sequence
        yield 'empty', FIXTURES['empty'], f'quote-{key}', [*sequence, 'normal .']


def main():
    inputs = [VIM, DRIVER, Path(__file__)]
    before = {str(path): fingerprint(path) for path in inputs}
    observations = []
    try:
        for profile, data, name, commands in cases():
            encoded = [command.encode() for command in commands]
            with tempfile.TemporaryDirectory(prefix='rv-expandtab-') as directory:
                case = Path(directory)
                body = case / 'body'
                body.write_bytes(data)
                expected = native_state(case, encoded)
                assert body.read_bytes() == data
                actual = rust_state(case, encoded)
                assert body.read_bytes() == data
            observations.append({'profile': profile, 'series': name, 'commands': commands,
                                 'native': expected, 'actual': actual, 'matched': expected == actual})
    finally:
        after = {str(path): fingerprint(path) for path in inputs}
        OUTPUT.parent.mkdir(parents=True, exist_ok=True)
        OUTPUT.write_text(json.dumps({'inputs': before, 'observations': observations,
                                      'integrity_errors': [name for name in before if before[name] != after[name]]},
                                     ensure_ascii=False, indent=2))
        assert before == after
    assert len(observations) == 199
    differences = [row for row in observations if not row['matched']]
    assert not differences, differences[:3]
    print(f'Expandtab and Insert quotation: {len(observations)} states matched Vim')


if __name__ == '__main__':
    main()
