#!/usr/bin/env python3
"""新規保存先を許す候補選択をNativeのwrite結果へ照合する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
patterns = ['missing*', 'plain-new', '{new,other}', '{new,new}', '{a,b}', '{,new}', r'new\ file', 'none?.rs', 'a*']
patterns += ['p-$RV_FILENAME_TEST', 'p-${RV_FILENAME_TEST}', 'p-$RV_FILENAME_TEST_EMPTY', 'p-$RV_FILENAME_TEST_MISSING', 'p-${RV_FILENAME_TEST_MISSING}']
environment = {**os.environ, 'RV_FILENAME_TEST': 'created', 'RV_FILENAME_TEST_EMPTY': ''}
for pattern in patterns:
    with tempfile.TemporaryDirectory(prefix='rust-vim-selection-') as directory:
        root = Path(directory)
        for name in ['a', 'b']:
            (root / name).write_bytes(b'old')
        script = ("call setline(1,'X')\nlet v:errmsg=''\nexecute " + json.dumps('write! ' + pattern)
                  + "\ncall writefile([json_encode([&shell,expand('%'),v:errmsg])],'state')\nqa!\n")
        subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es'], cwd=directory, input=script, text=True, env=environment, timeout=10)
        shell, expected, error = json.loads((root / 'state').read_text())
        # 選択処理には、Vimの保存前と同じ存在状態を渡す。
        for path in root.iterdir():
            if path.name not in ['a', 'b']:
                path.unlink()
        actual, = json.loads(subprocess.check_output(['target/debug/examples/filename-pattern-driver', shell, directory, pattern], text=True, env=environment, timeout=10))
        assert actual == (None if error else list(expected.encode())), (pattern, expected, error, actual)
print(f'Filename pattern pipeline: {len(patterns)} outcomes matched Vim 8.2')
