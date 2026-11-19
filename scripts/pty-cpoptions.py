#!/usr/bin/env python3
"""cpoptionsの重なり検索とマッピングの引用を実PTYで比較する。"""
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
output = Path(os.environ.get('RV_CPO_PTY', report.ROOT / 'target/cpoptions-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'abcdef\nnext\nlast\n'
overlap = b'aaaaa\naaaaa\n'
search_settings = b':set t_Co=16 is hls cpo='
cells = [(row, col) for row in (0, 1) for col in range(5)]
cases = [
    ('search-forward-nonoverlap', overlap, search_settings + b'aABceFs\r', b'/aa',
     [b'\r', b'n'], overlap, cells),
    ('search-backward-nonoverlap', overlap, search_settings + b'aABceFs\r', b'G$?aa',
     [b'\r', b'n'], overlap, cells),
    ('search-forward-overlap', overlap, search_settings + b'aABeFs\r', b'/aa',
     [b'\r', b'n'], overlap, cells),
    ('search-backward-overlap', overlap, search_settings + b'aABeFs\r', b'G$?aa',
     [b'\r', b'n'], overlap, cells),
    ('search-switch-overlap', overlap, search_settings + b'aABceFs\r', b'/aa\r',
     [b':set cpo-=c\r', b'n', b':set cpo+=c\r', b'n'], overlap, cells),
    ('mapping-space', original, b':set cpo-=B\r:nmap a\\ b x\r', b'a b\x1b',
     [], b'bcdef\nnext\nlast\n', ()),
    ('mapping-quoted-key-rhs', original, b':set cpo-=B\r:nmap zz i\\<Up><Esc>\r', b'zz',
     [], b'<Up>abcdef\nnext\nlast\n', ()),
    ('mapping-literal-angle', original, b':set cpo+=<\r:nmap <Up> x\r', b'<Up>',
     [], b'bcdef\nnext\nlast\n', ()),
    ('mapping-special-override', original, b':set cpo+=<\r:nmap <special><Up> x\r', b'\x1bOA',
     [], b'bcdef\nnext\nlast\n', ()),
]
records = []
for name, source, config, keys, following, expected, sample in cases:
    case = (name, source, config, keys, False)
    row = {'name': name, 'expected': list(expected)}
    for native, side in [(True, 'native'), (False, 'rust')]:
        row[side] = report.observe(case, b'', native, following=following,
                                   attribute_cells=sample)
    fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
    row['differences'] = [field for field in fields if row['native'][field] != row['rust'][field]]
    assert bytes(row['native']['saved']) == expected, name
    records.append(row)
    output.write_text(json.dumps(records))
    print(name, row['differences'], flush=True)
assert not any(row['differences'] for row in records)
print(f'cpoptions: {len(records)} Native/Main PTY pairs matched', flush=True)
