#!/usr/bin/env python3
"""t_cmのパラメータ展開と画面上のカーソル位置を実PTYで比較する。"""
import importlib.util
import json
import os
from pathlib import Path
import re

path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', path)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_OUTPUT_POSITION_PTY', report.ROOT / 'target/output-position-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = ('\n'.join(f'row {i:02}' for i in range(20)) + '\n').encode()
quoted_escape = b'\x16\x1b'
marker = quoted_escape + b'[?12l'
cases = [
    ('stack', marker + quoted_escape + b'[%i%p1%d;%p2%dH', rb'\d+;\d+', [4, 12]),
    ('padding', marker + quoted_escape + b'[%i%p1%02d;%p2%03dH', rb'\d{2};\d{3}', [4, 12]),
    ('constant-add', marker + quoted_escape + b'[%p1%{1}%+%d;%p2%{1}%+%dH', rb'\d+;\d+', [4, 12]),
    ('conditional', marker + quoted_escape + b'[%i%?%p1%{10}%<%t%p1%02d%e%p1%d%;;%p2%dH',
     rb'\d{2};\d+', [4, 12]),
    ('dynamic-variable', marker + quoted_escape + b'[%i%p1%Pa%ga%d;%p2%dH', rb'\d+;\d+', [4, 12]),
    ('percent', quoted_escape + b']0;rv%%cm\x16\x07' + marker + quoted_escape + b'[%i%p1%d;%p2%dH',
     rb'\d+;\d+', [4, 12]),
]
records = []
for name, capability, fields, native_cursor in cases:
    case = (name, original, b':set t_cm=' + capability + b'\r', b'12j4l', False)
    row = {'name': name}
    for native, side in [(True, 'native'), (False, 'rust')]:
        result = report.observe(case, b'', native, following=[b':set t_cm&\r', b'\x0c'])
        raw = bytes(result['raw'])
        result['emitted_address'] = bool(re.search(rb'\x1b\[\?12l\x1b\[' + fields + rb'H', raw))
        result['emitted_percent'] = b'\x1b]0;rv%cm\x07' in raw
        assert bytes(result['saved']) == original
        row[side] = result
    assert row['native']['post']['cursor'] == native_cursor
    assert row['native']['emitted_address'] and row['native']['emitted_percent'] == (name == 'percent')
    fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored',
              'emitted_address', 'emitted_percent')
    row['differences'] = [field for field in fields if row['native'][field] != row['rust'][field]]
    records.append(row)
    output.write_text(json.dumps(records))
    print(name, row['differences'], flush=True)
assert not any(row['differences'] for row in records)
print(f'Output positioning: {len(records)} Native/Main PTY pairs matched', flush=True)
