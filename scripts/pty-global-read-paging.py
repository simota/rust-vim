#!/usr/bin/env python3
"""global read/printのMore中断・再開と途中の保存本文を比較する。"""
import importlib.util
import json
from pathlib import Path
import re

SPEC = importlib.util.spec_from_file_location(
    'read_report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
REPORT.OTHER = b'added\n'
observations = []
cases = [(readonly, count, response, False, False)
         for readonly in [False, True] for count in [2, 22, 23, 30]
         for response in [b'q', b' ', b'\x03']]
cases += [(readonly, 30, response, True, False)
          for readonly in [False, True] for response in [b'q', b' ']]
cases += [(readonly, 30, response, False, True)
          for readonly in [False, True] for response in [b'q', b' ', b'\x03']]
for readonly, count, response, delete, undo in cases:
    original = b''.join(f'a{i:02}\n'.encode() for i in range(count))
    case = (f'read-paging-{readonly}-{count}-{response.hex()}-{delete}-{undo}', original,
            b':set ' + (b'ro' if readonly else b'noro') + b' report=2\r',
            b':g/^a/read <other>|p' + (b'|d' if delete else b'') + b'\r', readonly)

    def ready(screen):
        return 'Press ENTER' in screen['rows'][-1] or '-- More --' in screen['rows'][-1]

    def respond(screen):
        return response if '-- More --' in screen['rows'][-1] else b''

    def acknowledge(screen):
        return b'\r' if 'Press ENTER' in screen['rows'][-1] else b''

    following = [respond, acknowledge, b'\x0c'] + ([b'u', b'\x0c'] if undo else [])
    native = REPORT.observe(case, b'', True, following=following, ready=ready)
    actual = REPORT.observe(case, b'', False, following=following, ready=ready)
    completed = min(count, 23 - int(readonly)) if response != b' ' else count
    expected = b''.join(f'a{i:02}\n'.encode() + (b'added\n' if i < completed else b'')
                        for i in range(count))
    if delete:
        expected_lines = original.splitlines(keepends=True)
        if response != b' ':
            expected_lines.insert(completed, b'added\n')
        expected = b''.join(expected_lines)
    if undo:
        expected = original
    for result in [native, actual]:
        assert bytes(result['saved']) == expected
        assert bytes(result['source']) == original
        assert ('-- More --' in result['post']['rows'][-1]) == (count >= 22)
        assert len(result['following']) == len(following)
    differences = [key for key in ['saved', 'source', 'exit', 'restored'] if native[key] != actual[key]]
    phases = [(key, native[key], actual[key]) for key in ['during', 'post', 'acknowledged']]
    phases += [(f'following.{index}', n['screen'], a['screen'])
               for index, (n, a) in enumerate(zip(native['following'], actual['following']))]
    for phase, n, a in phases:
        if n is None or a is None:
            assert n is a
            continue
        if n['cursor'] != a['cursor']:
            differences.append(phase + '.cursor')
        if [re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in n['rows']] != [
                re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in a['rows']]:
            differences.append(phase + '.rows')
    observations.append({'readonly': readonly, 'count': count, 'response': list(response),
                         'delete': delete, 'undo': undo, 'native': native, 'rust': actual, 'differences': differences})
    (REPORT.ROOT / 'target/global-read-paging-pty.json').write_text(json.dumps({
        'vim_version': REPORT.VERSION, 'observations': observations}))
    print(readonly, count, list(response), delete, undo, differences, flush=True)
assert len(observations) == 34
assert not any(row['differences'] for row in observations), [
    (row['readonly'], row['count'], row['response'], row['differences'])
    for row in observations if row['differences']]
print('Global read paging: 34 Main/Native PTY pairs matched', flush=True)
