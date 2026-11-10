#!/usr/bin/env python3
"""Normal Ctrl-Cの終了案内、prefix取消echoと表示寿命を比較する。"""
import importlib.util
import json
from pathlib import Path
import re

SPEC = importlib.util.spec_from_file_location(
    'read_report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
REPORT.OTHER = b'unused\n'
CLEAN = 'Type  :qa  and press <Enter> to exit Vim'
DIRTY = 'Type  :qa!  and press <Enter> to abandon all changes and exit Vim'
observations = []
cases = []
for modified in [False, True]:
    edit = b'x' if modified else b''
    for prefix in [b'', b'2', b'd', b'd2', b'"a', b'"', b'g', b'r', b'm', b'q', b'@', b'v', b'i', b':foo', b'/foo']:
        footer = (DIRTY if modified else CLEAN) if not prefix else '' if prefix in [b'v', b'i', b':foo', b'/foo'] else ':set noro'
        case = (f'physical-{modified}-{prefix.hex()}', REPORT.TEXT,
                b':set noro\r' + edit + prefix, b'\x03', False)
        cases.append((case, [b'j', b'k', b'\x0c'], REPORT.TEXT[1:] if modified else REPORT.TEXT, footer))
    for silent in [False, True]:
        case = (f'mapped-{modified}-{silent}', REPORT.TEXT,
                b':set noro\r' + edit + b':nmap ' + (b'<silent> ' if silent else b'') + b'Q <C-C>\r', b'Q', False)
        cases.append((case, [b'j', b'k', b'\x0c'], REPORT.TEXT[1:] if modified else REPORT.TEXT, DIRTY if modified else CLEAN))
    case = (f'macro-{modified}', REPORT.TEXT, b':set noro\r' + edit + b'qa', b'\x03', False, b'q\x0c@a')
    cases.append((case, [b'j', b'k', b'\x0c'], REPORT.TEXT[1:] if modified else REPORT.TEXT, DIRTY if modified else CLEAN))
for count in [3, 30]:
    for modified in [False, True]:
        original = b''.join(f'L{i:02} abcdef\n'.encode() for i in range(count))
        case = (f'lifetime-{count}-{modified}', original,
                b':set noro\r' + (b'x' if modified else b''), b'\x03', False)
        keys = [b'j', b'k', b'G', b'\x03', b'gg', b'\x03', b'x', b'\x03', b'rX', b'\x03',
                b'J', b'\x03', b'dd', b'\x03', b'i', b'\x1b', b'\x0c']
        expected = b''.join(f'L{i:02} abcdef\n'.encode() for i in range(2, count))
        cases.append((case, keys, expected, DIRTY if modified else CLEAN))
for case, keys, expected, footer in cases:
    startup_ready = (lambda screen: screen['rows'][0] == case[1].splitlines()[0].decode()) if case[0].startswith('lifetime-') else None
    native = REPORT.observe(case, b'', True, following=keys, startup_ready=startup_ready)
    actual = REPORT.observe(case, b'', False, following=keys, startup_ready=startup_ready)
    for result in [native, actual]:
        assert bytes(result['saved']) == expected
        assert bytes(result['source']) == case[1]
        assert result['post']['rows'][-1] == footer
        assert len(result['following']) == len(keys)
    differences = [key for key in ['saved', 'source', 'exit', 'restored'] if native[key] != actual[key]]
    phases = [(key, native[key], actual[key]) for key in ['post', 'acknowledged']]
    phases += [(f'following.{index}', n['screen'], a['screen'])
               for index, (n, a) in enumerate(zip(native['following'], actual['following']))]
    for phase, n, a in phases:
        if n['cursor'] != a['cursor']:
            differences.append(phase + '.cursor')
        if [re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in n['rows']] != [
                re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in a['rows']]:
            differences.append(phase + '.rows')
    observations.append({'label': case[0], 'native': native, 'rust': actual, 'differences': differences})
    (REPORT.ROOT / 'target/normal-interrupt-hint-pty.json').write_text(json.dumps({
        'vim_version': REPORT.VERSION, 'observations': observations}))
    print(case[0], differences, flush=True)
assert len(observations) == 40
assert not any(row['differences'] for row in observations), [
    (row['label'], row['differences']) for row in observations if row['differences']]
print('Normal interrupt hints: 40 Main/Native PTY pairs matched', flush=True)
