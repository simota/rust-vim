#!/usr/bin/env python3
"""Compare terminal diagnostics for file marks owned by a removed buffer."""
from pathlib import Path
import importlib.util
import json
import os
helper = Path(__file__).with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', helper)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'other\n'
original = b'long first line\n  second\nlast words\n'
adopted = b'X\n Y\n'
prefix = b'G$mA:enew\riX\r Y\x1b'
cases = [
    ('line-jump', b"'A", 'E92: Buffer 1 not found'),
    ('exact-jump', b'`A', 'E92: Buffer 1 not found'),
    ('operator', b"d'A", 'E20: Mark not set'),
    ('ex-address', b":'Aprint\r", 'E20: Mark not set'),
]
output = Path(os.environ.get('RV_ADOPTED_MARK_PTY', 'target/adopted-file-marks-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
rows = []
for adopt in ('write', 'read'):
    prelude = prefix + (b':write! #\r' if adopt == 'write' else b':set cpo+=f\r:read #\r') + b'gg0'
    expected_source = adopted if adopt == 'write' else original
    expected_saved = adopted if adopt == 'write' else adopted + original
    for label, command, error in cases:
        sides = [report.observe((label, original, prelude, command, False), b'', native,
                                ready=lambda screen: any(error in line for line in screen['rows']),
                                expected_source=expected_source, disable_viminfo=True)
                 for native in (True, False)]
        fields = ('post', 'acknowledged', 'source', 'saved', 'exit', 'restored')
        differences = [key for key in fields if sides[0][key] != sides[1][key]]
        rows.append({'adopt': adopt, 'case': label, 'native': sides[0], 'rust': sides[1],
                     'differences': differences})
        output.write_text(json.dumps(rows, ensure_ascii=False))
        for side in sides:
            assert bytes(side['saved']) == expected_saved, (adopt, label, side['native'], side['saved'])
            assert side['post']['cursor'] == [0, 0], (adopt, label, side['native'], side['post'])
        print(adopt, label, differences, flush=True)
assert len(rows) == 8 and not any(row['differences'] for row in rows)
