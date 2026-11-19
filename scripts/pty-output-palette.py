#!/usr/bin/env python3
"""前景色と背景色の代替端末コードを実PTYで比較する。"""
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
output = Path(os.environ.get('RV_OUTPUT_PALETTE_PTY', report.ROOT / 'target/output-palette-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'alpha beta\nnext\nlast\n'
cells = [(0, 0), (0, 6), (1, 0), (3, 0), (3, 1)]
fg = b't_AF=\x16\x1b[38;5;%p1%03dm'
bg = b't_AB=\x16\x1b[48;5;%p1%03dm'
cases = [
    ('foreground', b't_Co=16 ' + fg, b'\x0c', b'\x1b[38;5;012m',
     [b':set t_AF&\r', b'\x0c']),
    ('background', b't_Co=16 hlsearch ' + bg, b'/beta\r', b'\x1b[48;5;011m',
     [b':set t_AB&\r', b'\x0c']),
    ('both', b't_Co=8 hlsearch ' + fg + b' ' + bg, b'/beta\r', b'\x1b[48;5;003m', []),
    ('implicit-color', b't_Co=16 t_AF=\x16\x1b[38;5;%03dm', b'\x0c',
     b'\x1b[38;5;012m', []),
    ('foreground-fallback', b't_Co=16 t_AF= ' + fg.replace(b't_AF', b't_Sf'),
     b'\x0c', b'\x1b[38;5;012m', []),
    ('background-fallback', b't_Co=16 hlsearch t_AB= ' + bg.replace(b't_AB', b't_Sb'),
     b'/beta\r', b'\x1b[48;5;011m', []),
    ('preferred-foreground', b't_Co=16 ' + fg.replace(b't_AF', b't_Sf'), b'\x0c', b'', []),
    ('preferred-background', b't_Co=16 hlsearch ' + bg.replace(b't_AB', b't_Sb'), b'/beta\r', b'', []),
    ('foreground-profile-count', fg, b'\x0c', b'\x1b[38;5;012m', []),
    ('background-profile-count', b'hlsearch ' + bg, b'/beta\r', b'\x1b[48;5;011m', []),
    ('foreground-empty-profile-count', b't_AF=', b'\x0c', b'', []),
    ('background-empty-profile-count', b'hlsearch t_AB=', b'/beta\r', b'', []),
    ('foreground-empty', b't_Co=16 t_AF=', b'\x0c', b'',
     [b':set t_AF&\r', b'\x0c']),
    ('background-empty', b't_Co=16 hlsearch t_AB=', b'/beta\r', b'',
     [b':set t_AB&\r', b'\x0c']),
]
records = []
for name, settings, keys, marker, following in cases:
    case = (name, original, b':set ' + settings + b'\r', keys, False)
    row = {'name': name, 'marker': list(marker)}
    for native, side in [(True, 'native'), (False, 'rust')]:
        result = report.observe(case, b'', native, following=following, attribute_cells=cells)
        result['emitted_marker'] = bool(marker and marker in bytes(result['raw']))
        if name.startswith('preferred-'):
            assert b'\x1b[38;5;012m' not in bytes(result['raw'])
            assert b'\x1b[48;5;011m' not in bytes(result['raw'])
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
print(f'Output palette: {len(records)} Native/Main PTY pairs matched', flush=True)
