#!/usr/bin/env python3
"""定義済み環境変数の前処理をNativeの実保存先へ照合する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
count = 0
for value in ['plain', '日本', 'with space', 'a-b', 'x_y']:
    environment = {**os.environ, 'RV_PATH_TEST': value}
    names = ['p-$RV_PATH_TEST', 'p-${RV_PATH_TEST}', 'p-$RV_PATH_TEST-end', 'p-${RV_PATH_TEST}-end']
    actual = json.loads(subprocess.check_output(['target/debug/examples/environment-driver', *names], env=environment, text=True))
    for name, rust in zip(names, actual):
        with tempfile.TemporaryDirectory(prefix='rust-vim-env-') as directory:
            script = "call setline(1, 'X')\nexecute " + json.dumps('write ' + name) + '\nqa!\n'
            subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es'], cwd=directory,
                           input=script, text=True, env=environment, check=True, timeout=10)
            files = list(Path(directory).iterdir())
            assert len(files) == 1
            assert os.fsencode(files[0].name) == bytes(rust), (name, value, files, rust)
            assert files[0].read_bytes() == b'X\n'
            count += 1
print(f'Filename environment preprocessing: {count} destinations matched Vim 8.2')
