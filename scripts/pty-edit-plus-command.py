#!/usr/bin/env python3
""":edit +commandの実アプリ画面・cursor・保存・端末復元を固定Vimと比較する。"""
from pathlib import Path
import importlib.util
import json
import os

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'first\n  second\nlast\n'
cases = [
    ('last', b'+', b'first\n  second\nlast\n'),
    ('line', b'+2', b'first\n  second\nlast\n'),
    ('search', b'+/second', b'first\n  second\nlast\n'),
    ('set', b'+set\\ nu', b'first\n  second\nlast\n'),
    ('inner-bar', b'+set\\ nu|set\\ sw=3', b'first\n  second\nlast\n'),
    ('normal', b'+normal!\\ x', b'irst\n  second\nlast\n'),
    ('normal-pipe', b'+normal!\\ x|x', b'rst\n  second\nlast\n'),
    ('inner-error', b'+bogus', b'first\n  second\nlast\n'),
]
output = Path(os.environ.get('RV_EDIT_PLUS_PTY_OBSERVATIONS', 'target/edit-plus-command-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
rows = []
for name, plus, expected in cases:
    command = b':edit ' + plus + b' <other> | set report=9\r'
    row = {'case': name, 'command': list(command)}
    first = expected.split(b'\n')[0].decode()
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe((name, b'alpha\nnext\nlast\n', b'', command, False),
                                   b'', native, ready=lambda screen: first in screen['rows'][0] or (
                                       name == 'inner-error'
                                       and any('E492: Not an editor command: bogus' in line for line in screen['rows'])
                                       and 'Press ENTER' in screen['rows'][-1]),
                                   following=[b':set report?\r', b'\x1b\x0c'])
        output.write_text(json.dumps(rows + [row]))
    row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored']
                          if row['native'][key] != row['rust'][key]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    for side in ['native', 'rust']:
        assert row[side]['saved'] == list(expected)
        assert row[side]['source'] == list(b'alpha\nnext\nlast\n')
        assert row[side]['exit'] == 0 and row[side]['restored']
    print(name, row['differences'], flush=True)
assert len(rows) == 8 and not any(row['differences'] for row in rows)
