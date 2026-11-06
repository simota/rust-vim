#!/usr/bin/env python3
""":p/:./:~の連結を実環境のcwd/homeとVimへ照合する。"""
import json
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
# HOMEを変更せず、リポジトリ内の一時ディレクトリから比較する。
home = Path.home()
with tempfile.TemporaryDirectory(prefix='.rv-relative-', dir=Path.cwd()) as directory:
    root = Path(directory)
    (root / 'real' / 'inner').mkdir(parents=True)
    (root / 'link').symlink_to('real/inner', target_is_directory=True)
    names = ['', '.', '..', './', '../', 'file', 'real/file', 'missing/file',
             'real/../file', 'missing/../file', 'link/file', 'link/../file',
             './file', 'real', 'real/', 'real/.', 'real/..', 'link', 'link/',
             'link/..', 'a//b', '日/本', 'real//inner/file', '~/file']
    names += [directory + '/' + name for name in names.copy()]
    names += [str(home), str(home) + '/', str(home) + '-other/file', '/tmp/file']
    modifiers = [':.', ':~', ':p:.', ':p:~', ':~:.', ':.:~', ':~:.:~', ':p:.:~:.', ':8:.', ':p:8:~']
    pairs = [[name, modifier] for modifier in modifiers for name in names]
    script = ('let results = []\nfor pair in ' + json.dumps(pairs, ensure_ascii=False)
              + "\ncall add(results, fnamemodify(pair[0], pair[1]))\nendfor\n"
              + "call writefile([json_encode(results)], 'results')\nqa!\n")
    subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es'],
                   cwd=directory, input=script, text=True, check=True, timeout=10)
    expected = json.loads((root / 'results').read_text())
    actual = []
    for modifier in modifiers:
        values = json.loads(subprocess.check_output(
            ['target/debug/examples/filename-modifier-driver', directory, str(home), modifier, *names],
            text=True, timeout=10))
        assert all(used == len(modifier) for _, used in values)
        actual.extend(bytes(path) for path, _ in values)
    assert len(expected) == len(actual) == len(pairs)
    for (name, modifier), native, rust in zip(pairs, expected, actual):
        assert native.encode() == rust, (name, modifier, native, rust)
print(f'Filename relative paths: {len(pairs)} byte results matched Vim 8.2')
