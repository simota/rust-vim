#!/usr/bin/env python3
"""設定シェルによるglobの順序・重複・区切りをNativeへ照合する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
with tempfile.TemporaryDirectory(prefix='rust-vim-shell-glob-') as directory:
    root = Path(directory)
    for name in ['a', 'b', 'c', 'with space', 'xa1', 'xa2', 'xb1', 'xb2', '{a,b}', 'p-']:
        (root / name).touch()
    (root / 'dir').mkdir()
    patterns = ['{a,b}', '{b,a}', '{a,a}', '{{a,b},c}', '{a}', '{}', '{,a}', 'x{a,b}{1,2}',
                r'\{a,b\}', '{dir,a}', r'{with\ space,a}', '`printf "a\nb\n"`']
    environment = {**os.environ, 'RV_PATH_EMPTY': ''}
    script = ('let results=[]\nfor p in ' + json.dumps(patterns)
              + "\ncall add(results,glob(p,0,1))\nendfor\ncall writefile([json_encode([&shell,results])],'results')\nqa!\n")
    subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es'], cwd=directory,
                   input=script, text=True, env=environment, check=True, timeout=10)
    shell, expected = json.loads((root / 'results').read_text())
    actual = json.loads(subprocess.check_output(['target/debug/examples/shell-glob-driver', shell, directory, 'literal', *patterns], env=environment, text=True, timeout=10))
    assert len(actual) == len(expected) == len(patterns)
    for pattern, native, rust in zip(patterns, expected, actual):
        assert [name.encode() for name in native] == [bytes(name) for name in rust], (pattern, native, rust)
print(f'Shell glob expansion: {len(patterns)} path lists matched Vim 8.2')
