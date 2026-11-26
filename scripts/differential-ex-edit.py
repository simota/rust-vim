#!/usr/bin/env python3
""":editの本文・cursor・41register・71markと保存バイトをVim 8.2と照合。"""
import json
from pathlib import Path
import subprocess
import tempfile
from differential import vim_state

MARKS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.'`\"<>"
# 初期本文、打鍵、別ファイル。全件に実ファイルのload/saveを使う。
CASES = [
    ('abc\n  second\nlast', ':e!\r', '  next'),
    ('abc\n  second\nlast', 'iX\x1bG$:e!\r', '  next'),
    ('abc\n  second\nlast', 'iX\x1bG$:e!\ru', '  next'),
    ('abc\n  second\nlast', 'iX\x1bG$:e!\ru\x12', '  next'),
    ('abc\n  second\nlast', 'vj\x1b:e!\r', '  next'),
    ('abc\n  second\nlast', 'G$ma:e!\r', '  next'),
    ('abc\n  second\nlast', 'iX\x1b:e\r', '  next'),
    ('abc\n  second\nlast', ':edit {other}\r', '  next'),
    ('abc\n  second\nlast', 'G$ma:edi {other}\r:e #\r', '  next'),
    ('abc\n  second\nlast', 'iX\x1b:e! {other}\r:e #\ru', '  next'),
    ('abc\n  second\nlast', 'iX\x1b:w\r:e {other}\r:e #\ru', '  next'),
    ('abc\n  second\nlast', ':e {other} | e #\r', '  next'),
    ('abc\n  second\nlast', ':e | e\ruu', '  next'),
    ('abc', ':e {other}\r', ''),
    ('', ':e!\ru', 'next'),
    ('abc', ':e {other}\riX\x1b:e!\ru', '日文'),
    ('abc', ':e {other}\r:e #\rg-g+', 'next'),
    ('abc', ':e {bad}\r', 'next'),
    ('abc', ':e {bad} | e {other}\r', 'next'),
    ('abc', 'iX\x1biY\x1bu:e! {other}\r:e #\rg-g+', 'next'),
    ('abc', 'iX\x1biY\x1bu:e! {other}\r:e #\riZ\x1bg-', 'next'),
    ('abc', 'iX\x1biY\x1bu:e! {other}\r:e #\riZ\x1bg-g+', 'next'),
    ('日本\n  文', 'G$ma:e!\ru', 'other'),
    ('abc', ':e {other}\r:e!\r', ''),
    *[('abc\n  second\nlast', edit + ':e!\r' + undo, 'next')
      for edit in ['dd', 'Gdd', 'oX\x1b', 'GoX\x1b', 'GccX\x1b', 'dG']
      for undo in ['u', 'u\x12']],
    *[('  head\n  second\nlast', move + setup + ':' + command + '\r' + after, 'other')
      for setup in ['', ':set cpo+=g\r', ':set cpo+=g\r:set cpo-=g\r']
      for move, command, after in [
          ('G$', 'edit', ''), ('G$', 'edit! %', ''), ('G$', 'edit +2', ''),
          ('G$', 'edit +.', ''), ('G$', 'edit +. %', ''), ('G$', 'edit +', ''),
          ('G$', r'edit +normal\!\ x', ''), ('G$', 'edit | 2print', ''),
          ('G$', 'edit | normal! x', ''), ('Goextra\x1b', 'edit!', ''),
          ('Goextra\x1b', 'edit!', 'u'), ('Goextra\x1b', 'edit!', 'u\x12'),
          ('Goextra\x1b', 'edit', ''),
      ]],
    *[('abc\n  second\nlast', prior + 'iX\x1b:' + command + '\r', 'other')
      for prior in ['', ':edit {other}\r:edit #\r']
      for command in [
          'edit {other}', 'edit {bad}', 'edit +2 {other}', 'edit %',
          'silent! edit {other} | set report=0', 'edit {other} | normal! x',
          'edit {other}\r:edit! #', 'set awa readonly\r:edit {other}',
          'set awa readonly\r:edit %', 'edit % | normal! x',
          'silent edit {other} | normal! x',
      ]],
    *[('  first\n  second\nlast', move + command, 'other')
      for move in ('G$gg0', 'G$gg0l', 'G$gg^', 'G$gg$', 'G$gg0j0', 'G$gg0j$', 'G$gg0jj0')
      for command in (':edit\r', ':edit! %\r')],
    *[('  first\n  second\nlast', 'G$gg0j$' + command, 'other')
      for command in (':silent edit\r', ':edit +2\r', ":edit | ''print\r", ":edit\r`'")],
    ('first\nsecond\nlast', 'G$mA:enew\riX\n Y\x1b:write! #\rgg0:edit\r', 'other'),
]
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('ex-edit-native.json').read_text(encoding='utf-8'))
assert len(fixed) == len(CASES)
for index, (initial, template, other) in enumerate(CASES):
    assert fixed[index]['input'] == [initial, template, other]
    with tempfile.TemporaryDirectory(prefix='rust-vim-ex-edit-') as temp:
        directory = Path(temp)
        target = directory / 'other'
        target.write_text(other + ('\n' if other else ''))
        bad = directory / 'missing' / 'file'
        keys = template.format(other=target, bad=bad)
        expected = vim_state(initial, keys, directory, observed_registers='.:/%#', observed_marks=MARKS)
        paths = [directory / 'vim-input', target, bad]
        expected_files = {str(path): path.read_bytes() for path in paths if path.exists()}
        (directory / 'vim-input').write_text(initial + ('\n' if initial else ''))
        target.write_text(other + ('\n' if other else ''))
        key_file = directory / 'keys'
        key_file.write_text(keys)
        actual = json.loads(subprocess.check_output([
            'target/debug/examples/ex-driver', str(directory / 'vim-input'), str(key_file)
        ], text=True, timeout=10))
        actual_files = {str(path): path.read_bytes() for path in paths if path.exists()}
        assert actual == expected, {'case': index, 'keys': repr(keys), 'vim': expected, 'rust': actual}
        assert actual_files == expected_files, {'case': index, 'vim_files': expected_files, 'rust_files': actual_files}
        for editor, state, files in (('native', expected, expected_files), ('rust', actual, actual_files)):
            observation = {
                'input': [initial, template, other],
                'cursor': state['cursor'],
                'files': {Path(name).name: list(content) for name, content in files.items()},
            }
            assert observation == fixed[index], ('fixed Ex edit', index, editor, fixed[index], observation)
print(f'Ex edit: {len(CASES)} complete states and file bytes matched Vim 8.2')
