#!/usr/bin/env python3
"""readを伴わないNormal undoの表示済みmessageと後続移動を比較する。"""
import importlib.util
import json
from pathlib import Path
import re

SPEC = importlib.util.spec_from_file_location(
    'read_report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
REPORT.OTHER = b'unused\n'
observations = []
for count in [3, 30]:
    original = b'abcdef\n' + b''.join(f'L{i:02}\n'.encode() for i in range(1, count))
    case = (f'normal-undo-message-{count}', original, b':set ro report=100\r', b'xu', True)
    keys = [b'j', b'k', b'l', b'h', b'G', b'gg', b'\x0c']
    native = REPORT.observe(case, b'', True, following=keys)
    actual = REPORT.observe(case, b'', False, following=keys)
    assert bytes(native['saved']) == bytes(actual['saved']) == original
    differences = [key for key in ['saved', 'source', 'exit', 'restored'] if native[key] != actual[key]]
    phases = [(key, native[key], actual[key]) for key in ['during', 'post', 'acknowledged']]
    assert len(native['following']) == len(actual['following']) == len(keys)
    phases += [(f'following.{index}', n['screen'], a['screen'])
               for index, (n, a) in enumerate(zip(native['following'], actual['following']))]
    for phase, n, a in phases:
        if n['cursor'] != a['cursor']:
            differences.append(phase + '.cursor')
        if [re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in n['rows']] != [
                re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in a['rows']]:
            differences.append(phase + '.rows')
    observations.append({'count': count, 'native': native, 'rust': actual, 'differences': differences})
    (REPORT.ROOT / 'target/history-message-lifetime-pty.json').write_text(json.dumps({
        'vim_version': REPORT.VERSION, 'observations': observations}))
    print(count, differences, flush=True)
assert len(observations) == 2
assert not any(row['differences'] for row in observations), [
    (row['count'], row['differences']) for row in observations if row['differences']]
print('Normal undo message lifetime: 2 Main/Native PTY pairs matched', flush=True)
