#!/usr/bin/env python3
"""Exのputを警告、確認待ち、確認後の画面と保存まで固定Vimで比較する。"""
import importlib.util
import json
from pathlib import Path

path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', path)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'

body = b'first\nsecond\n  third\nfourth\nfifth\nsixth\nseventh\n'
yank = b':1,3y a\r'
readonly = yank + b':set ro\r'
charwise = b'"ay2w'
rows = body.splitlines(keepends=True)
linewise_insertion = b''.join(rows[:3])
inserted = b''.join(rows[:2]) + linewise_insertion + b''.join(rows[2:])
inserted_charwise = b''.join(rows[:2]) * 2 + b''.join(rows[2:])
with_last_insert = b'iXYZ\x1b'
cases = [
    ('after', yank, b'2put a', False, b'', inserted),
    ('before', yank, b'2put! a', False, b'', rows[0] + linewise_insertion + b''.join(rows[1:])),
    ('zero', yank, b'0put a', False, b'', linewise_insertion + body),
    ('end', yank, b'$put a', False, b'', body + linewise_insertion),
    ('range-print', yank, b'2put a | 1,3p', False, b'', inserted),
    ('charwise', charwise, b'2put a', False, b'', inserted_charwise),
    ('black-hole', b'', b'2put _', False, b'', b''.join(rows[:2]) + b'\n' + b''.join(rows[2:])),
    ('empty', b'', b'2put z', False, b'', body),
    ('silent-error', b'', b'silent! 2put z | set report?', False, b'', body),
    ('trailing', b'', b'2put a 2', False, b'', body),
    ('readonly', readonly, b'2put a', True, b'', inserted),
    ('readonly-tail', readonly, b'1p | 2put a | 1,3p', True, b'', inserted),
    ('readonly-control-c', readonly, b'2put a', True, b'\x03', inserted),
    ('readonly-char-control-c', charwise + b':set ro\r', b'2put a', True, b'\x03', inserted_charwise),
    ('readonly-silent', readonly, b'silent 2put a', False, b'', inserted),
    ('dot', with_last_insert, b'2put .', False, b'', b'XYZfirst\nsecXYZond\n' + b''.join(rows[2:])),
    ('dot-tail', with_last_insert, b'2put . | 1p', False, b'', b'XXYZYZfirst\n' + b''.join(rows[1:])),
]

records = []
output = report.ROOT / 'target/ex-put-pty.json'
output.parent.mkdir(parents=True, exist_ok=True)
fields = ('during', 'post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
for name, prelude, command, warning, interrupt, expected in cases:
    case = (name, body, prelude, b':' + command + b'\r', warning)
    native, rust = [report.observe(case, interrupt, native, following=[b'j', b'\x0c'],
                                   disable_viminfo=True) for native in (True, False)]
    differences = [field for field in fields if native[field] != rust[field]]
    records.append({'name': name, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps(records))
    for result in (native, rust):
        assert bytes(result['saved']) == expected, name
        assert bytes(result['source']) == body, name
        assert result['exit'] == 0 and result['restored'], name
    print(name, differences, flush=True)
assert not any(row['differences'] for row in records)
print(f'Ex put: {len(records)} Native/Main PTY pairs matched', flush=True)
