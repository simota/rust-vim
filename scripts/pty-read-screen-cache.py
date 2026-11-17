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
STANDARD_KEYS = [b'gg', b'x', b'u', b'G', b'\x0c']
TESTS = [(size, at, count, 'movement', STANDARD_KEYS) for size, at, count in CASES]
for size in [3, 30]:
    TESTS += [
        (size, 0, 1, 'join', [b'gg', b'x', b'u', b'x', b'l', b'rZ', b'J', b':set report=100\r', b'\x0c']),
        (size, 0, 1, 'delete', [b'gg', b'x', b'u', b'dd', b'\x0c']),
        (size, 0, 1, 'message', [b'gg', b'x', b'u', b'j', b'k', b'l', b'h', b'G', b'gg', b'\x0c']),
    ]
TESTS.append((30, 0, 1, 'bottom', [b'21j', b'j', b'k', b'\x0c']))
TESTS += [(3, 0, 1, 'wrapped-read', STANDARD_KEYS),
          (30, 0, 1, 'wrapped-read', STANDARD_KEYS),
          (30, 0, 1, 'wrapped-tail', STANDARD_KEYS),
          (30, 0, 1, 'number', STANDARD_KEYS)]
TESTS.append((30, 0, 1, 'redraw-move', [b'\x0c', b'22j', b'j', b'k', b'\x0c']))
TESTS += [(3, 0, 1, 'noro-movement', STANDARD_KEYS),
          (30, 0, 1, 'noro-movement', STANDARD_KEYS),
          (30, 0, 1, 'noro-join', [b'gg', b'x', b'u', b'x', b'l', b'rZ', b'J', b':set report=100\r', b'\x0c']),
          (30, 0, 1, 'noro-delete', [b'gg', b'x', b'u', b'dd', b'\x0c']),
          (3, 0, 1, 'noro-mode', [b'gg', b'x', b'u', b'$', b'a', b'X', b'\x03', b'\x0c'])]
assert [(size, at, count) for size, at, count, _, _ in TESTS[:8]] == CASES
rows = []
for size, at, count, kind, keys in TESTS:
    readonly = not kind.startswith('noro-')
    variant = kind.removeprefix('noro-')
    lines = [f'L{i:02}'.encode() for i in range(size)]
    lines[at] = b'abcdef'
    if variant == 'mode':
        lines[0] = b'a' * 80
    if variant == 'wrapped-tail':
        lines[1] = b'B' * 91
    original = b'\n'.join(lines) + b'\n'
    inserted = b'added' + (b'x' * 90 if variant == 'wrapped-read' else b'')
    REPORT.OTHER = (inserted + b'\n') * count
    label = f'cache-{size}-{at}-{count}' + ('' if kind == 'movement' else '-' + kind)
    prelude = b':set ' + (b'ro' if readonly else b'noro') + b' report=100' + (b' number' if variant == 'number' else b'') + b'\r'
    case = (label, original, prelude,
            b':g/^a/read <other>\r', readonly)
    def completed(screen):
        return any(('other"' in row and f'{count}L,' in row and f'{len(REPORT.OTHER)}B' in row)
                   or (not readonly and inserted[:20].decode() in row)
                   for row in screen['rows'])
    native = REPORT.observe(case, b'', True, following=keys, ready=completed)
    actual = REPORT.observe(case, b'', False, following=keys, ready=completed)
    expected_lines = lines[:at + 1] + [inserted] * count + lines[at + 1:]
    if variant == 'join':
        expected_lines[:2] = [b'bZdef added']
    elif variant == 'delete':
        del expected_lines[0]
    elif variant == 'mode':
        expected_lines[0] += b'X'
    expected = b'\n'.join(expected_lines) + b'\n'
    assert bytes(native['saved']) == expected and bytes(actual['saved']) == expected
    differences = [key for key in ['saved', 'source', 'exit', 'restored']
                   if native[key] != actual[key]]
    assert (native['during'] is not None) == (actual['during'] is not None) == readonly
    phases = [(name, native[name], actual[name])
              for name in ['during', 'post', 'acknowledged'] if native[name] is not None]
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
    rows.append({'kind': kind, 'size': size, 'at': at, 'count': count,
                 'native': native, 'rust': actual, 'differences': differences})
    (REPORT.ROOT / 'target/read-screen-cache-pty.json').write_text(json.dumps({
        'vim_version': REPORT.VERSION, 'observations': rows}))
    print(kind, size, at, count, differences, flush=True)
assert len(rows) == len(TESTS) == 25
assert not any(row['differences'] for row in rows), [
    (row['kind'], row['size'], row['at'], row['count'], row['differences'])
    for row in rows if row['differences']]
print('Read screen cache: 25 Main/Native PTY pairs matched', flush=True)
