#!/usr/bin/env python3
"""太字と属性リセットの代替端末コードを実PTYで比較する。"""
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
output = Path(os.environ.get('RV_OUTPUT_STYLES_PTY', report.ROOT / 'target/output-styles-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'alpha beta\nnext\nlast\n'
cells = [(0, 0), (0, 6), (1, 0), (3, 0), (3, 1)]
cases = [
    ('reset-style', b't_Co=16 hlsearch t_me=\x16\x1b[0;0m',
     b'/beta\r', b'\x1b[0;0m', [b':set nohls\r', b':set t_me&\r']),
    ('reset-style-empty', b't_Co=16 hlsearch t_me=', b'/beta\r', b'',
     [b':set nohls\r', b':set t_me&\r', b'\x0c']),
    ('bold', b't_Co=0 t_md=\x16\x1b[1;1m', b'\x0c', b'\x1b[1;1m', []),
    ('bold-empty', b't_Co=0 t_md=', b'\x0c', b'', [b':set t_md&\r', b'\x0c']),
    ('bold-live', b't_Co=0', b':set t_md=\x16\x1b[1;1m\r',
     b'\x1b[1;1m', [b'\x0c', b':set t_md&\r', b'\x0c']),
]
records = []
for name, settings, keys, marker, following in cases:
    case = (name, original, b':set ' + settings + b'\r', keys, False)
    row = {'name': name, 'marker': list(marker)}
    for native, side in [(True, 'native'), (False, 'rust')]:
        result = report.observe(case, b'', native, following=following, attribute_cells=cells)
        result['emitted_marker'] = bool(marker and marker in bytes(result['raw']))
        assert bytes(result['saved']) == original
        row[side] = result
    fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored',
              'emitted_marker')
    row['differences'] = [field for field in fields if row['native'][field] != row['rust'][field]]
    assert row['native']['emitted_marker'] == bool(marker), name
    records.append(row)
    output.write_text(json.dumps(records))
    print(name, row['differences'], flush=True)
assert not any(row['differences'] for row in records)
print(f'Output styles: {len(records)} Native/Main PTY pairs matched', flush=True)
