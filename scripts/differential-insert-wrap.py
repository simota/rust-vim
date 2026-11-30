#!/usr/bin/env python3
"""Compare Insert wrapping and width options with the pinned Vim."""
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
REFERENCE = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
DRIVER = ROOT / 'target/debug/examples/ex-driver'
OUTPUT = Path(os.environ.get('RV_INSERT_WRAP_OBSERVATIONS', ROOT / 'target/insert-wrap-differential.json'))
OPTIONS = ['tw', 'wm', 'bin']
MARKS = ['a', 'b', 'c', '[', ']', '^', '.']
SETUPS = ['set tw=8', 'set tw=8 wm=2', 'set tw=0 wm=68', 'set tw=8 bin', 'set bin tw=8']
INSERTIONS = ['Ared blue green yellow', 'Iaa bb cc dd', 'aab-cd-ef-gh', 'o   aa bb cc dd',
              'A no trailing ', 'A\tfoo bar', 'A a 日本語 本 末', 'A aa bb cc\x08d']
COMMENT_AND_TEXT = ['', 'aa bb dd ee ff  tail', 'aa bb dd ee ff tail', 'あいうえおかきくけこ',
                    '// hello', '# hello', '/* hello', ' * hello', '*/ hello', '> hello', '- hello',
                    '000 111 222 333 444 555']
CORNER_INSERTIONS = ['Ared blue green', '4laX', 'A z\b\b', 'A \x16x61bc de', 'Iaa bb cc dd',
                     'A\tfoo bar', 'Aaa\rbb cc dd ee']

PROBE = r'''
set nofixeol
let errors = []
for cmd in readfile('commands', 'b')
  if cmd =~ '^normal' | let &ul = &ul | endif
  try
    execute cmd
  catch
    call add(errors, matchstr(v:exception, 'E\d\+: .*'))
  endtry
endfor
let options = {}
for option in ['tw', 'wm', 'bin']
  let options[option] = {'local': eval('&l:'.option), 'global': eval('&g:'.option)}
endfor
let marks = {}
for m in ['a','b','c','[',']','^','.']
  let marks[m] = getpos("'".m)[1:2]
endfor
let inserted = getreg('.')
let bytes = empty(inserted) ? [] : map(range(strlen(inserted)), 'char2nr(strpart(inserted, v:val, 1), 1)')
let state = {'text': join(getline(1, '$'), "\n"), 'cursor': getpos('.')[1:2],
      \ 'options': options, 'insert': bytes, 'sequence': undotree().seq_cur, 'marks': marks, 'errors': errors}
call writefile([json_encode(state)], 'state')
qa!
'''


def cases():
    for initial, setup, insertion in product(['', ' prefilled line', '日本e\u0301\t中'], SETUPS, INSERTIONS):
        yield 'wrap', initial, [setup, 'normal! ' + insertion + '\x1b']
    for initial, setup, insertion in product(COMMENT_AND_TEXT, ['set tw=8', 'set tw=12', 'set tw=8 et'],
                                              CORNER_INSERTIONS):
        yield 'corners', initial, [setup, 'normal! ' + insertion + '\x1b']
    marked = ['normal! 0wmawmbwmc', 'set tw=6', 'normal! Ax\x1b']
    for follow in [[], ['normal! u'], ['normal! u', 'normal! \x12']]:
        yield 'corners', 'aa bb cc dd', marked + follow
    yield 'corners', 'aa bb cc dd', ['set tw=6', 'normal! Axy\b\b\b\b\x1b']
    for settings in [
        ['set tw=8 wm=6', 'set tw=-1'],
        ['set tw=8 wm=6', 'setglobal tw=-1'],
        ['set tw=8 wm=6', 'setlocal tw=-1'],
        ['set tw=8 wm=6', 'set wm=-1'],
        ['set tw=8 wm=6', 'set bin', 'enew!', 'setlocal nobin'],
        ['set tw=8 wm=6', 'set bin', 'set all&', 'enew!', 'setlocal bin', 'setlocal nobin'],
        ['set wm=68 number', 'normal! Ared blue green yellow\x1b'],
        ['set tw=8', 'normal! Ared blue green yellow\x1b', 'normal! u', 'normal! .'],
    ]:
        yield 'settings', '', settings
    extended = [
        "//note", "//   note", "\t// note", "/*note", "    /* note", "/* note */",
        "> > note", ">> note", " \t> \tnote", "%note", "XCOMM note", "    - note",
        "## note", "#\ttext", "  */note", "one   two   three four", "𐐀 abc\t末尾",
    ]
    for initial, width, insertion in product(extended, [4, 8, 12], [
        "Ax yy zzz", "A\tww xyz", "A  \x16x61bc  de", "0I aa bb cc",
        "A red  blue   green ", "A yyy\x08\x08\x08",
    ]):
        yield 'extended', initial, [f'set tw={width}', 'normal! ' + insertion + '\x1b']


def observe(case, commands):
    encoded = [cmd.encode() for cmd in commands]
    (case / 'commands').write_bytes(b'\n'.join(encoded))
    subprocess.run([str(REFERENCE), '--cmd', 'set backspace=indent,eol,start', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '--not-a-term', '-S', 'probe'],
                   cwd=case, env=dict(os.environ, HOME=str(case)), stdin=subprocess.DEVNULL,
                   capture_output=True, timeout=15, check=True)
    expected = json.loads((case / 'state').read_bytes())
    program = {'commands': [], 'byte_commands': [list(cmd) for cmd in encoded],
               'byte_times': [1000] * len(encoded), 'time_steps': {}, 'observe_native_text': True,
               'observed_options': OPTIONS, 'observe_register_bytes': True}
    (case / 'program').write_text(json.dumps(program))
    result = subprocess.run([str(DRIVER), '', 'program', '--commands'], cwd=case,
                            capture_output=True, timeout=15, check=True)
    observed = json.loads(result.stdout)
    actual = {name: observed[name] for name in ['text', 'cursor', 'options']}
    actual.update({
        'insert': observed['register_bytes']['.'][0],
        'sequence': observed['history']['seq_cur'],
        'marks': {name: observed['marks'][name] for name in MARKS},
        'errors': [line.decode() for data in observed['byte_command_output']
                   for line in bytes(data).splitlines() if line.startswith(b'E') and b':' in line],
    })
    return expected, actual


def fingerprints():
    return {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in [REFERENCE, DRIVER, Path(__file__)]}


def main():
    inputs = fingerprints()
    observations = []
    with tempfile.TemporaryDirectory(prefix='rv-insert-wrap-') as directory:
        case = Path(directory)
        (case / 'probe').write_text(PROBE)
        body = case / 'body'
        for group, initial, settings in cases():
            data = (initial + '\n').encode() if initial else b''
            body.write_bytes(data)
            commands = ['edit body', *settings]
            expected, actual = observe(case, commands)
            assert body.read_bytes() == data
            observations.append({'group': group, 'initial': initial, 'commands': commands,
                                 'expected': expected, 'actual': actual,
                                 'differences': [name for name in expected if expected[name] != actual[name]]})
    assert inputs == fingerprints()
    assert Counter(row['group'] for row in observations) == {'wrap': 120, 'corners': 256, 'settings': 8, 'extended': 306}
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps({'inputs': inputs, 'observations': observations}, ensure_ascii=False, indent=2))
    differences = [row for row in observations if row['differences']]
    assert not differences, differences[:3]
    print(f'Insert wrapping: {len(observations)} states matched Vim')


if __name__ == '__main__':
    main()
