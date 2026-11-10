#!/usr/bin/env python3
"""More中の実SIGINT、次の入力packetの破棄と部分保存を比較する。"""
import importlib.util
import json
from pathlib import Path
import re
import signal

SPEC = importlib.util.spec_from_file_location(
    'read_report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
REPORT.OTHER = b'added\n'
observations = []
cases = [(readonly, 30, response, 1, False, 'read')
         for readonly in [False, True] for response in [b'q', b' ', b'\r', b'b', b'x', b' jjj']]
cases += [(readonly, 30, b' ', 2, False, 'read') for readonly in [False, True]]
cases += [(readonly, 30, response, 1, True, 'read') for readonly in [False, True] for response in [b'q', b' ']]
cases += [(readonly, count, b' ', 1, False, 'read')
          for readonly in [False, True] for count in [22, 23]]
cases += [(False, 30, response, 1, False, kind)
          for response in [b'q', b' '] for kind in ['history', 'history-delete']]
cases = [(*case, False) for case in cases]
cases += [(True, 30, response, 1, True, 'read', True) for response in [b'q', b' ']]
for readonly, count, response, repeats, undo, kind, warning_followup in cases:
    original = b''.join(f'a{i:02}\n'.encode() for i in range(count))
    case = (f'more-sigint-{readonly}-{count}-{response.hex()}-{repeats}-{undo}-{kind}-{warning_followup}', original,
            b':set ' + (b'ro' if readonly else b'noro') + b' report=2\r',
            b':g/^a/read <other>|p\r', readonly)
    if kind != 'read':
        case = (case[0], original, b'iX\x1bu' * 30 + b':set noro report=2\r',
                b':undolist' + (b'|d' if kind == 'history-delete' else b'') + b'\r', False)

    def ready(screen):
        return '-- More --' in screen['rows'][-1]

    def respond(screen):
        return response if '-- More --' in screen['rows'][-1] else b''

    def acknowledge(screen):
        return b'\r' if 'Press ENTER' in screen['rows'][-1] else b''

    following = [signal.SIGINT] * repeats + [respond, acknowledge, b'\x0c']
    following += [b'u', b'\x0c'] if undo else []
    if warning_followup:
        following += [b':set ro\r', b':read\r', b'\x03', acknowledge, b'\x0c']
    native = REPORT.observe(case, b'', True, following=following, ready=ready)
    actual = REPORT.observe(case, b'', False, following=following, ready=ready)
    completed = min(count, 23 - int(readonly)) if kind == 'read' else 0
    expected = b''.join(f'a{i:02}\n'.encode() + (b'added\n' if i < completed else b'')
                        for i in range(count)) if not undo else original
    for result in [native, actual]:
        assert bytes(result['saved']) == expected
        assert bytes(result['source']) == original
        assert len(result['following']) == len(following)
        assert '-- More --' in result['post']['rows'][-1]
        for phase in result['following'][:repeats]:
            assert phase['signal'] == signal.SIGINT
            assert phase['screen'] == result['post']
        assert 'Press ENTER' not in result['following'][repeats]['screen']['rows'][-1]
        assert '-- More --' not in result['following'][repeats]['screen']['rows'][-1]
        if warning_followup:
            assert any(REPORT.WARNING in row for row in result['following'][repeats + 6]['screen']['rows'])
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
    observations.append({'readonly': readonly, 'response': list(response), 'repeats': repeats,
                         'undo': undo, 'warning_followup': warning_followup, 'count': count, 'kind': kind, 'native': native, 'rust': actual, 'differences': differences})
    (REPORT.ROOT / 'target/more-sigint-pty.json').write_text(json.dumps({
        'vim_version': REPORT.VERSION, 'observations': observations}))
    print(readonly, count, list(response), repeats, undo, kind, warning_followup, differences, flush=True)
assert len(observations) == 28
assert not any(row['differences'] for row in observations), [
    (row['readonly'], row['response'], row['repeats'], row['undo'], row['differences'])
    for row in observations if row['differences']]
print('More SIGINT: 28 Main/Native PTY pairs matched', flush=True)
