#!/usr/bin/env python3
"""置換の1バイト区切りを履歴・診断・実保存バイトとともに比較する。"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

VIM = shutil.which('vim')
assert subprocess.check_output([VIM, '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
DRIVER = Path(os.environ.get('RV_EX_DRIVER', 'target/debug/examples/ex-driver')).resolve()
OUTPUT = Path(os.environ.get('RV_SUBSTITUTE_BYTE_DELIMITER_OBSERVATIONS',
                             'target/substitute-byte-delimiters.json'))
INITIAL = b'a a\na a\n'

cases = []
for unit in ['§', 'é', '—', '。', '★', '🚲', '\u0301']:
    d = unit.encode()
    for replacement, tail in [
        (b'X', d), (b'X', b''), (b'X', d + b' | set nu'), (b'X\\' + d + b'Y', d),
        (b'[&]', d), (b'X', d + b'e'), (b'X', d + b'g'), (b'X', d + b' | 2s'),
    ]:
        cases.append([b's' + d + b'a' + d + replacement + tail])
for d in [b'\xff', b'\xc2', b'\x80']:
    cases.extend([
        [b's' + d + b'a' + d + b'X' + d + b' | set nu'],
        [b's' + d + b'[a]' + d + b'[&]' + d + b'g'],
        [b's' + d + b'a' + d + b'X' + d + b'junk | set nu'],
        [b's' + d + b'a' + d + b'X|' + d + b' | s/a/Y/'],
    ])
cases.extend([
    [b's/a/X/', b's\xc2\xa7a\xc2\xa9Y\xc2\x82 | set nu', b's'],
    [b's/a/X/', b's\xc2\xa7[a\xc2\xa9]\xc2\xa7Y\xc2\xa7', b's'],
    [b's/a/X/', b's\xffa\xffY\xffjunk', b's'],
    [b's?\\va\\??[&]?g'],
    [b's/a/[&]/g'],
])
assert len(cases) == 73
for setup in [[], [b'/a'], [b's/a/X/'], [b's/a/X/x'], [b's//X/'], [b's//X/e']]:
    for command in [
        b's', b'&', b'~', b's r', b's//Y/', b's//Y/e',
        br's\/Y/', br's\?Y?', br's\&Y&', br's\&Y&e',
        b's\\', br's\xYx', br's\xYx | s/a/Z/',
    ]:
        cases.append(setup + [command])
assert len(cases) == 151
for setup in [[], [b's/a/Z/'], [b'set nomagic', b's/a/Z/']]:
    for command in [
        b's/a/X\x16/ | set nu', b's/a/X\x16/g | set nu',
        b's/a/X\x16/ "comment', b's/a/\x16/ | set nu',
        b's/a/X\\/Y/ | set nu',
        b's/a\x16/X/ | set nu', b's/a\x16/X/g | set nu', b's/a\x16/X|Y/ | set nu',
        b's/[a\x16/]/X/ | set nu', b's/\\[a\x16/]/X/ | set nu',
        b's/a/X\x16/ | s/a/Y/',
        b's\\/X\x16/ | set nu', b's\\?X\x16? | set nu', b's\\&X\x16& | set nu',
        b's!a!X\x16! | set nu', b's\x16a\x16X\x16 | set nu',
    ]:
        cases.append(setup + [command])
assert len(cases) == 199
for setup in [[], [b's/a/Z/'], [b'set nomagic', b's/a/Z/']]:
    for command in [
        b's/a/X/\nset nu', b's/a/X/g\nset nu', b's/a/X/\n s/a/Y/',
        b's/a/X\nY/ | set nu', b's/a/X\\\nY/ | set nu', b's/a/X\x16\nY/ | set nu',
        b's/a/X/\x16\nset nu', b's/a/X/ "comment\nset nu', b's/a/X\nset nu',
    ]:
        cases.append(setup + [command])
cases.extend([b's/a/Z/', command + b'\nset nu'] for command in (b's', b'&', b'~'))
for delimiter in (b'\n', b'\r', b'\x0b', b'\x0c'):
    cases.append([delimiter.join((b's', b'a', b'X', b' | set nu'))])
for pattern in (b'X\nY', b'X\\\nY', b'[\n]', br'X\nY'):
    cases.append([b's/a/X\nY/', b's/' + pattern + b'/Z/ | set nu'])
assert len(cases) == 237

NATIVE = r'''
function! Bytes(text)
  return map(range(strlen(a:text)), 'char2nr(strpart(a:text, v:val, 1), 1)')
endfunction
call cursor(1, 1)
let diagnostics = []
for index in range(str2nr(readfile('count')[0]))
  let err = ''
  try
    execute join(readfile('command-' . index, 'b'), "\n")
  catch
    let err = v:exception
  endtry
  call add(diagnostics, err)
endfor
call writefile([json_encode([map(diagnostics, {_, text -> Bytes(text)}), Bytes(@/)])], 'text-state')
call writefile([json_encode([[line('.'), col('.')], {'global': &g:number, 'local': &l:number}])], 'state')
silent write!
qa!
'''


def compare(commands, root):
    source = root / 'buffer'
    source.write_bytes(INITIAL)
    (root / 'count').write_text(str(len(commands)))
    for index, command in enumerate(commands):
        (root / f'command-{index}').write_bytes(command)
    (root / 'observe.vim').write_text(NATIVE)
    subprocess.run([VIM, '-Nu', 'NONE', '-n', '-i', 'NONE', '-es', 'buffer', '-S', 'observe.vim'],
                   cwd=root, check=True, timeout=10, capture_output=True)
    cursor, number = json.loads((root / 'state').read_text())
    diagnostic_bytes, pattern = json.loads((root / 'text-state').read_text())
    diagnostics = list(map(bytes, diagnostic_bytes))
    assert len(commands) == len(diagnostics)
    # Vimscript catch prefixes a diagnostic with the Ex command that raised it.
    diagnostics = [row.partition(b'):')[2] if row.startswith(b'Vim(') else row
                   for row in diagnostics]
    native = {'saved': list(source.read_bytes()), 'cursor': cursor, 'number': number,
              'pattern': pattern,
              'diagnostics': list(map(list, diagnostics))}

    source.write_bytes(INITIAL)
    (root / 'program').write_text(json.dumps({
        'commands': [], 'byte_commands': [list(command) for command in commands + [b'w!']],
        'observed_options': ['number'], 'observe_register_bytes': True,
    }))
    state = json.loads(subprocess.check_output([str(DRIVER), str(source), str(root / 'program'),
                                               '--commands'], cwd=root, timeout=10))
    actual = {'saved': list(source.read_bytes()), 'cursor': state['cursor'],
              'number': state['options']['number'], 'pattern': state['register_bytes']['/'][0],
              'diagnostics': state['byte_command_output'][:-1]}
    return {'commands': [list(command) for command in commands], 'native': native, 'rust': actual,
            'differences': [key for key in native if native[key] != actual[key]]}


rows = []
for commands in cases:
    with tempfile.TemporaryDirectory(prefix='rust-vim-substitute-byte-delimiters-') as temp:
        rows.append(compare(commands, Path(temp)))
failures = [row for row in rows if row['differences']]
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
OUTPUT.write_text(json.dumps({'observed': len(rows), 'rows': rows, 'failures': failures}, indent=2))
assert not failures, [(cases[rows.index(row)], row['differences']) for row in failures]
print(f'Substitute byte delimiters: {len(rows)} matched Vim 8.2')
