#!/usr/bin/env python3
"""t_Coの端末配色を実PTYのセル属性で比較する。"""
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
output = Path(os.environ.get('RV_OUTPUT_COLORS_PTY', report.ROOT / 'target/output-colors-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'alpha\nnext\nlast\n'
positions = [(0, 0), (0, 4), (3, 0), (3, 1)]
cases = [(str(colors), colors, []) for colors in (0, 1, 2, 3, 4, 7, 8, 9, 15, 16, 88, 256)]
cases.append(('live-switch', 16, [b':set t_Co=0\r', b':set t_Co=8\r', b':set t_Co=16\r']))
records = []
for name, colors, later in cases:
    config = f':set hlsearch incsearch t_Co={colors}\r'.encode()
    row = {'name': name, 'colors': colors}
    for native, side in [(True, 'native'), (False, 'rust')]:
        row[side] = report.observe((name, original, config, b'\x0c', False),
                                    b'', native, following=[b'/alp', b'\r', *later],
                                    attribute_cells=positions)
    keys = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
    row['differences'] = [k for k in keys if row['native'][k] != row['rust'][k]]
    records.append(row)
    output.write_text(json.dumps(records))
    print(name, row['differences'], flush=True)
assert len(records) == len(cases) and not any(row['differences'] for row in records)
print(f'Output colors: {len(records)} Native/Main PTY pairs matched', flush=True)
