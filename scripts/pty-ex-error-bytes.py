#!/usr/bin/env python3
"""数値引用入力で作った非scalar Exエラーの画面・ACK・保存・端末復元を比較する。"""
from pathlib import Path
import importlib.util
import json
import os

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
original = b'one\nlast\n'
cases = [('surrogate', b'ud800'), ('above-unicode', b'U00110000'),
         ('six-byte', b'U7fffffff')]
output = Path(os.environ.get('RV_EX_ERROR_BYTE_PTY_OBSERVATIONS', 'target/ex-error-bytes-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
rows = []
for name, literal in cases:
    command = b':bogus\x16' + literal + b'\r'
    row = {'name': name, 'command': list(command)}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe((name, original, b'', command, False), b'', native,
                                   ready=lambda screen: any('E492: Not an editor command: bogus' in line
                                                            for line in screen['rows']),
                                   following=[b'\x0c'])
        output.write_text(json.dumps(rows + [row]))
    row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source',
                                         'saved', 'exit', 'restored']
                          if row['native'][key] != row['rust'][key]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    for side in ['native', 'rust']:
        assert row[side]['source'] == row[side]['saved'] == list(original)
        assert row[side]['exit'] == 0 and row[side]['restored']
    print(name, row['differences'], flush=True)
assert len(rows) == 3 and not any(row['differences'] for row in rows)
