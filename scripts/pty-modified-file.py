#!/usr/bin/env python3
"""ファイル操作の拒否診断と端末表示を固定Vimと比較する。"""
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
modified = b'Xabc\n'
prefix = b':normal! iX\r'
save_error = 'E37: No write since last change (add ! to override)'
cases = [(name, b'abc\n', prelude, command, expected, save_error)
         for name, prelude, command, expected in [
    ('quit', prefix, b':quit\r', modified),
    ('edit', prefix, b':edit <other>\r', modified),
    ('edit-same', prefix, b':edit\r', modified),
    ('edit-file-options', prefix, b':edit ++ff=dos <other>\r', modified),
    ('enew', prefix, b':enew\r', modified),
    ('quit-unnamed', b':enew\r' + prefix, b':quit\r', b'X\n'),
    ('quit-readonly', prefix + b':set ro\r', b':quit\r', modified),
    ('quit-chain', prefix, b':quit | set number\r', modified),
]]
unnamed_error = 'E32: No file name'
readonly_error = "E45: 'readonly' option is set (add ! to override)"
partial_error = 'E140: Use ! to write partial buffer'
source = b'abc\nnext\nlast\n'
unnamed = b':enew\r'
unnamed_edit = unnamed + prefix
readonly = b':set ro\r'
cases += [(name, source, prelude, command, expected, error)
          for name, prelude, command, expected, error in [
    ('write-unnamed', unnamed, b':write\r', b'', unnamed_error),
    ('write-force-unnamed-modified', unnamed_edit, b':write!\r', b'X\n', unnamed_error),
    ('write-quit-unnamed', unnamed_edit, b':wq\r', b'X\n', unnamed_error),
    ('write-quit-force-unnamed-readonly', unnamed_edit + readonly, b':wq!\r', b'X\n', unnamed_error),
    ('write-unnamed-range', unnamed_edit, b':1write\r', b'X\n', unnamed_error),
    ('write-readonly', readonly, b':write\r', source, readonly_error),
    ('write-quit-readonly', readonly, b':wq\r', source, readonly_error),
    ('write-partial-readonly', readonly, b':1write\r', source, readonly_error),
    ('write-partial-current', b'gg', b':1write\r', source, partial_error),
    ('write-partial-quit-current', b'gg', b':1wq\r', source, partial_error),
    ('write-refusal-bar', b'gg', b':1write | set number\r', source, partial_error),
]]
rows = []
for name, initial, prelude, command, expected, error in cases:
    row = {'name': name}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe(
            (name, initial, prelude, command, False), b'', native,
            ready=lambda screen: screen['rows'][-1] == error,
        )
        assert bytes(row[side]['saved']) == expected, (name, side)
        assert bytes(row[side]['source']) == initial, (name, side)
    assert row['native']['post']['rows'][-1] == error, name
    fields = ('post', 'acknowledged', 'source', 'saved', 'exit', 'restored')
    row['differences'] = [field for field in fields if row['native'][field] != row['rust'][field]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(name, row['differences'], flush=True)
assert not any(row['differences'] for row in rows)
print(f'modified file refusal: {len(rows)} Native/Main PTY pairs matched', flush=True)
