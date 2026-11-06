#!/usr/bin/env python3
"""パス要素の照合結果を実ファイルに対するVim globへ照合する。"""
import json
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
names = ['a', 'b', 'c', 'foo.rs', 'bar.txt', '日本', '日', 'é', '.hidden', '[', 'star*', 'a-b', ']', '-']
patterns = ['*', '?', '??', '*.rs', '[ab]', '[!a]', '[^a]', '[a-c]', '[日é]', '.*', '[.]hidden', r'\.hidden', '[', r'star\*', 'a?b', '*a*', r'[a\-c]', '[]a]', '[-a]']
with tempfile.TemporaryDirectory(prefix='rust-vim-glob-') as directory:
    for name in names:
        (Path(directory) / name).touch()
    script = ('let out=[]\nfor p in ' + json.dumps(patterns, ensure_ascii=False)
              + "\ncall add(out,glob(p,0,1))\nendfor\ncall writefile([json_encode(out)],'result')\nqa!\n")
    subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es'], cwd=directory, input=script, text=True, check=True, timeout=10)
    expected = json.loads((Path(directory) / 'result').read_text())
for pattern, matches in zip(patterns, expected):
    actual = json.loads(subprocess.check_output(['target/debug/examples/glob-driver', pattern, *names], text=True))
    assert actual == [name in matches for name in names], (pattern, matches, actual)
print(f'Glob component matches: {len(names) * len(patterns)} results matched Vim 8.2')
