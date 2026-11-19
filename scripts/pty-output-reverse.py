#!/usr/bin/env python3
"""単色検索や入力時の反転属性と代替端末コードを比較する。"""
import importlib.util
import json
import os
from pathlib import Path

path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', path)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
os.environ['NO_COLOR'] = ''
output = Path(os.environ.get('RV_OUTPUT_REVERSE_PTY', report.ROOT / 'target/output-reverse-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'alpha beta\nnext\nlast\n'
cells = [(0, 0), (0, 6), (0, 7), (3, 0)]
marker = b'\x1b[7;7m'
mr = b't_mr=\x16' + marker
so = b't_so=\x16' + marker
se = b't_se=\x16\x1b[27;27m'
cases = [
    ('mono-search', b't_Co=0 hlsearch ' + mr, b'/beta\r', True, b''),
    ('mono-preview', b't_Co=0 incsearch ' + mr, b'/beta', True, b'\x1b'),
    ('color-preview', b't_Co=16 incsearch ' + mr, b'/beta', True, b'\x1b'),
    ('mono-search-reverse-empty', b't_Co=0 hlsearch t_mr=', b'/beta\r', False, b''),
    ('mono-search-no-standout-fallback', b't_Co=0 hlsearch t_mr= ' + so + b' ' + se,
     b'/beta\r', False, b''),
    ('visual-mono', b't_Co=0 ' + mr, b'vl', True, b'\x1b'),
]
records = []
for name, settings, keys, emitted_marker, cleanup in cases:
    case = (name, original, b':set ' + settings + b'\r', keys, False)
    row = {'name': name}
    for native, side in [(True, 'native'), (False, 'rust')]:
        result = report.observe(case, b'', native, attribute_cells=cells, cleanup=cleanup)
        result['emitted_marker'] = marker in bytes(result['raw'])
        assert bytes(result['saved']) == original
        row[side] = result
    fields = ('post', 'acknowledged', 'source', 'saved', 'exit', 'restored', 'emitted_marker')
    row['differences'] = [field for field in fields if row['native'][field] != row['rust'][field]]
    assert row['native']['emitted_marker'] == emitted_marker, name
    records.append(row)
    output.write_text(json.dumps(records))
    print(name, row['differences'], flush=True)
assert not any(row['differences'] for row in records)
print(f'Output reverse: {len(records)} Native/Main PTY pairs matched', flush=True)
