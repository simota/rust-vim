#!/usr/bin/env python3
"""行末消去とカーソル表示の代替端末コードを実PTYで比較する。"""
import importlib.util
import json
import os
from pathlib import Path

path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', path)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_OUTPUT_ACTIONS_PTY', report.ROOT / 'target/output-actions-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
tail = b'\nnext\nlast\n'
line = b'alpha beta gamma delta epsilon'
other_marker = b'\x1b[0K'
cases = [
    ('clear-eol', line, b't_ce=\x16' + other_marker, b'D', other_marker, b''),
    ('clear-eol-after-wide', '界'.encode() + line, b't_ce=\x16' + other_marker,
     b'lD', other_marker, '界'.encode()),
    ('clear-eol-without-clear', line, b't_cl= t_ce=\x16' + other_marker,
     b'\x0c', other_marker, line),
    ('clear-eol-empty-fallback', line, b't_cl= t_ce=', b'D', b'', b''),
    ('cursor-hide', line, b't_vi=\x16\x1b[?25l\x16\x1b[?12l',
     b'\x0c', b'\x1b[?25l\x1b[?12l', line),
    ('cursor-show', line, b't_ve=\x16\x1b[?25h\x16\x1b[?12l',
     b'\x0c', b'\x1b[?25h\x1b[?12l', line),
    ('cursor-hide-empty', line, b't_vi=', b'\x0c', b'', line),
    ('cursor-show-empty', line, b't_ve=', b'\x0c', b'', line),
    ('cursor-both-empty', line, b't_vi= t_ve=', b'\x0c', b'', line),
    ('cursor-both-empty-reversed', line, b't_ve= t_vi=', b'\x0c', b'', line),
    ('cursor-both-empty-separate', line, b't_vi=', b'\x0c', b'', line),
]
records = []
for name, before, settings, keys, marker, after in cases:
    case = (name, before + tail, b':set ' + settings + b'\r', keys, False)
    row = {'name': name, 'marker': list(marker)}
    following = []
    if name == 'cursor-both-empty-separate':
        following += [b':set t_ve=\r', b'\x0c']
    if name.startswith('cursor-'):
        following += [b':set t_vi& t_ve&\r', b'\x0c']
    for native, side in [(True, 'native'), (False, 'rust')]:
        row[side] = report.observe(case, b'', native, following=following, cursor_visibility=True)
        if following:
            assert row[side]['following'][-1]['screen']['cursor_visible'], (name, side)
        row[side]['emitted_marker'] = bool(marker and marker in bytes(row[side]['raw']))
        assert bytes(row[side]['saved']) == after + tail, (name, side)
    hidden = {'cursor-show-empty', 'cursor-both-empty', 'cursor-both-empty-reversed'}
    assert row['native']['post']['cursor_visible'] == (name not in hidden), name
    if name == 'cursor-both-empty-separate':
        assert all(frame['screen']['cursor_visible'] for frame in row['native']['following']), name
    fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored',
              'emitted_marker')
    row['differences'] = [field for field in fields if row['native'][field] != row['rust'][field]]
    assert row['native']['emitted_marker'] == bool(marker), name
    records.append(row)
    output.write_text(json.dumps(records))
    print(name, row['differences'], flush=True)
assert not any(row['differences'] for row in records)
print(f'Output actions: {len(records)} Native/Main PTY pairs matched', flush=True)
