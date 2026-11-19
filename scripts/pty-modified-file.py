#!/usr/bin/env python3
"""未保存のファイル操作が出すE37と端末表示を固定Vimと比較する。"""
import importlib.util
import json
import os
from pathlib import Path

helper = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', helper)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'next\ntarget\n'
output = Path(os.environ.get('RV_E37_PTY', report.ROOT / 'target/modified-file-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
initial = b'abc\n'
modified = b'Xabc\n'
prefix = b':normal! iX\r'
save_error = 'E37: No write since last change (add ! to override)'
cases = [
    ('quit', prefix, b':quit\r', modified),
    ('edit', prefix, b':edit <other>\r', modified),
    ('edit-same', prefix, b':edit\r', modified),
    ('edit-file-options', prefix, b':edit ++ff=dos <other>\r', modified),
    ('enew', prefix, b':enew\r', modified),
    ('quit-unnamed', b':enew\r' + prefix, b':quit\r', b'X\n'),
    ('quit-readonly', prefix + b':set ro\r', b':quit\r', modified),
    ('quit-chain', prefix, b':quit | set number\r', modified),
]
rows = []
for name, prelude, command, expected in cases:
    row = {'name': name}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe(
            (name, initial, prelude, command, False), b'', native,
            ready=lambda screen: screen['rows'][-1] == save_error,
        )
        assert bytes(row[side]['saved']) == expected, (name, side)
        assert bytes(row[side]['source']) == initial, (name, side)
    assert row['native']['post']['rows'][-1] == save_error, name
    fields = ('post', 'acknowledged', 'source', 'saved', 'exit', 'restored')
    row['differences'] = [field for field in fields if row['native'][field] != row['rust'][field]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(name, row['differences'], flush=True)
assert not any(row['differences'] for row in rows)
print(f'modified file refusal: {len(rows)} Native/Main PTY pairs matched', flush=True)
