#!/usr/bin/env python3
"""global read後のセル再利用と後続操作をNative/Mainで比較する。"""
import importlib.util
import json
import re
from pathlib import Path

SPEC = importlib.util.spec_from_file_location(
    'read_report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)

CASES = [(3, 0, 1), (3, 0, 2), (6, 0, 1), (30, 0, 1),
         (30, 0, 2), (30, 0, 3), (30, 1, 1), (30, 5, 1)]
rows = []
for size, at, count in CASES:
    lines = [f'L{i:02}'.encode() for i in range(size)]
    lines[at] = b'abcdef'
    original = b'\n'.join(lines) + b'\n'
    REPORT.OTHER = b'added\n' * count
    keys = [b'gg', b'x', b'u', b'G', b'\x0c']
    case = (f'cache-{size}-{at}-{count}', original, b':set ro report=100\r',
            b':g/^a/read <other>\r', True)
    native = REPORT.observe(case, b'', True, following=keys)
    actual = REPORT.observe(case, b'', False, following=keys)
    expected_lines = lines[:at + 1] + [b'added'] * count + lines[at + 1:]
    expected = b'\n'.join(expected_lines) + b'\n'
    assert bytes(native['saved']) == expected and bytes(actual['saved']) == expected
    differences = [key for key in ['saved', 'source', 'exit', 'restored']
                   if native[key] != actual[key]]
    phases = [(name, native[name], actual[name])
              for name in ['during', 'post', 'acknowledged']]
    assert len(native['following']) == len(actual['following']) == len(keys)
    phases += [(f'following.{index}', n['screen'], a['screen'])
               for index, (n, a) in enumerate(zip(native['following'], actual['following']))]
    for phase, n, a in phases:
        if n['cursor'] != a['cursor']:
            differences.append(phase + '.cursor')
        native_rows = [re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in n['rows']]
        actual_rows = [re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in a['rows']]
        if native_rows != actual_rows:
            differences.append(phase + '.rows')
    rows.append({'size': size, 'at': at, 'count': count,
                 'native': native, 'rust': actual, 'differences': differences})
    (REPORT.ROOT / 'target/read-screen-cache-pty.json').write_text(json.dumps({
        'vim_version': REPORT.VERSION, 'observations': rows}))
    print(size, at, count, differences, flush=True)
assert len(rows) == 8
assert not any(row['differences'] for row in rows), [
    (row['size'], row['at'], row['count'], row['differences'])
    for row in rows if row['differences']]
print('Read screen cache: 8 Main/Native PTY pairs matched', flush=True)
