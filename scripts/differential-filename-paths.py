#!/usr/bin/env python3
""":pのI/O側処理を、Vimの既存/不存在/リンク解決とバイト単位で照合する。"""
import json
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
with tempfile.TemporaryDirectory(prefix='rust-vim-paths-') as directory:
    root = Path(directory)
    (root / 'real' / 'inner').mkdir(parents=True)
    (root / 'link').symlink_to('real/inner', target_is_directory=True)
    (root / 'file').write_text('data')
    names = ['', '.', '..', './', '../', 'file', 'real/file', 'missing/file',
             'real/../file', 'missing/../file', 'link/file', 'link/../file',
             './file', 'real', 'real/', 'real/.', 'real/..', 'link', 'link/',
             'link/..', 'file/../x', 'a//b', '日/本', 'real//inner/file']
    names += [directory + '/' + name for name in names.copy()]
    script = ('let results = []\nfor name in ' + json.dumps(names, ensure_ascii=False)
              + "\ncall add(results, fnamemodify(name, ':p'))\nendfor\n"
              + "call writefile([json_encode(results)], 'results')\nqa!\n")
    subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es'],
                   cwd=directory, input=script, text=True, check=True, timeout=10)
    expected = json.loads((root / 'results').read_text())
    actual = json.loads(subprocess.check_output(
        ['target/debug/examples/filename-driver', directory, *names], text=True, timeout=10))
    assert len(expected) == len(actual) == len(names)
    for name, native, rust in zip(names, expected, actual):
        assert native.encode() == bytes(rust), (name, native, bytes(rust))
print(f'Filename absolute paths: {len(names)} byte results matched Vim 8.2')
