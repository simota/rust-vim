#!/usr/bin/env python3
"""設定ファイル内と対話中の<SID>展開を固定Vimと比較する。"""
import importlib.util
import json
import os
from pathlib import Path
import tempfile

path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', path)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_PASTETOGGLE_SCRIPT_PTY',
                             report.ROOT / 'target/pastetoggle-script-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'alpha\nnext\nlast\n'
cases = [
    ('source', b'set pt=<SID>jk\n', b':set pt?\r', [b':set pt=', b'\t', b'\x1b\x0c']),
    ('source-after-expansion', b'set shell=$HOME/shell | set pt=<SID>jk\n', b':set pt?\r', []),
    ('interactive', b'set pt=<SID>jk\n', b':set pt=<SID>xx\r', [b':set pt?\r']),
    ('interactive-chain', b'', b':set pt=<SID>xx tw=9 | set wm=7\r', [b':set tw? wm?\r']),
    ('interactive-expand', b'', b':set pt=<SID>xx shell=$HOME/shell | set wm=7\r', [b':set wm? pt?\r']),
]
records = []
with tempfile.TemporaryDirectory(prefix='rv-pastetoggle-script-') as directory:
    root = Path(directory)
    config = root / 'init.vim'
    for name, source, command, following in cases:
        config.write_bytes(source)
        row = {'name': name}
        for side, native in [('native', True), ('rust', False)]:
            row[side] = report.observe((name, original, b'', command, False),
                                       b'', native, following=following, startup_config=config)
        keys = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
        row['differences'] = [k for k in keys if row['native'][k] != row['rust'][k]]
        records.append(row)
        output.write_text(json.dumps(records))
        print(name, row['differences'], flush=True)
assert not any(row['differences'] for row in records)
print(f'Paste toggle script: {len(records)} Native/Main PTY pairs matched', flush=True)
