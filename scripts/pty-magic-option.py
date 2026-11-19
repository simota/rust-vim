#!/usr/bin/env python3
"""magicの初期モードと保存した検索モードを固定Vimと実端末で比較する。"""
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
output = Path(os.environ.get('RV_MAGIC_PTY', report.ROOT / 'target/magic-option-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'origin\na1b\na2b\na.b\na3b\na.b\nend\n'
settings = b':set t_Co=16 is hls '
cells = [(1, 0), (2, 0), (3, 0), (4, 0), (5, 0)]
cases = [
    ('preview-nomagic', b'nomagic', b'/a.b', [b'\r', b':set magic\r', b'n'], original),
    ('preview-magic', b'magic', b'/a.b', [b'\r', b':set nomagic\r', b'n'], original),
    ('preview-inline-magic', b'nomagic', b'/\\ma.b', [b'\r', b'n'], original),
    ('preview-inline-nomagic', b'magic', b'/\\Ma.b', [b'\r', b'n'], original),
    ('empty-repeat', b'nomagic', b'/a.b\r', [b':set magic\r', b'//', b'\r'], original),
    ('global-saved-pattern', b'nomagic', b'/a.b\r', [b':set magic\r', b':g//d\r'],
     b'origin\na1b\na2b\na3b\nend\n'),
    ('substitute-saved-pattern', b'nomagic', b'/a.b\r', [b':set magic\r', b':%s//X/g\r'],
     b'origin\na1b\na2b\nX\na3b\nX\nend\n'),
    ('forward-repeat-direction', b'magic', b'/a.b\r', [b'n', b'N'], original),
    ('backward-repeat-direction', b'magic', b'G?a.b\r', [b'n', b'N'], original),
    ('repeat-end-offset', b'magic', b'/a.b/e+1\r', [b'/\r', b'n', b'//\r'], original),
    ('repeat-start-offset', b'magic', b'/a.b/b+1\r', [b'n', b'N'], original),
    ('repeat-zero-line-offset', b'magic', b'/a.b/+0\r', [b'n', b'N'], original),
    ('repeat-negative-line-offset', b'magic', b'G?a.b?-1\r', [b'n'], original),
    ('repeat-with-operator', b'magic', b'/a.b\r', [b':set is\r', b'yn'], original),
    ('empty-with-operator', b'magic', b'/a.b\r', [b':set is\r', b'y//\r'], original),
    ('repeat-wrap-message', b'magic', b'G/a.b\r', [b':set is\r', b'N'], original),
]
records = []
for name, option, keys, following, expected in cases:
    case = (name, original, settings + option + b'\r', keys, False)
    row = {'name': name}
    for native, side in [(True, 'native'), (False, 'rust')]:
        result = report.observe(case, b'', native, following=following, attribute_cells=cells)
        row[side] = result
    fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
    row['differences'] = [field for field in fields if row['native'][field] != row['rust'][field]]
    assert bytes(row['native']['saved']) == expected, name
    records.append(row)
    output.write_text(json.dumps(records))
    print(name, row['differences'], flush=True)
assert not any(row['differences'] for row in records)
print(f'Magic option: {len(records)} Native/Main PTY pairs matched', flush=True)
