#!/usr/bin/env python3
"""物理packet内Ctrl-Cの前後破棄をNativeの全画面・保存byteへ比較する。"""
import importlib.util
import json
from pathlib import Path
import re

SPEC = importlib.util.spec_from_file_location(
    'read_report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
REPORT.OTHER = b'unused\n'
cases = []
for code in [b'\x03', b'\x1b[27;5;99~', b'\x1b[27;5;67~', b'\x1b[99;5u', b'\x1b[67;5u']:
    for prefix, suffix in [(b'x', b''), (b'iZ', b''), (b'x', b'x'),
                           (b'x', b'iY\x1b'), (b'x' + code + b'iY', b'x')]:
        cases.append((code, b'', prefix + code + suffix))
    for prelude in [b'x', b'i', b'v']:
        cases.append((code, prelude, b'x' + code + b'ix\x1b'))
observations = []
for code, prelude, packet in cases:
    case = (prelude.hex() + '-' + packet.hex(), REPORT.TEXT, b':set noro\r' + prelude, packet, False)
    expected = REPORT.TEXT[1:] if prelude == b'x' else REPORT.TEXT
    native = REPORT.observe(case, b'', True, following=[b'j', b'k', b'\x0c', b'x', b'u'])
    actual = REPORT.observe(case, b'', False, following=[b'j', b'k', b'\x0c', b'x', b'u'])
    differences = [key for key in ['saved', 'source', 'exit', 'restored'] if native[key] != actual[key]]
    phases = [(key, native[key], actual[key]) for key in ['post', 'acknowledged']]
    phases += [(f'following.{i}', n['screen'], a['screen'])
               for i, (n, a) in enumerate(zip(native['following'], actual['following']))]
    for phase, n, a in phases:
        if n['cursor'] != a['cursor']:
            differences.append(phase + '.cursor')
        normalize = lambda rows: [re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in rows]
        if normalize(n['rows']) != normalize(a['rows']):
            differences.append(phase + '.rows')
    observations.append({'label': case[0], 'native': native, 'rust': actual, 'differences': differences})
    (REPORT.ROOT / 'target/raw-interrupt-pty.json').write_text(json.dumps({
        'vim_version': REPORT.VERSION, 'observations': observations}))
    for result in [native, actual]:
        assert bytes(result['saved']) == expected, (case[0], result['native'], result['saved'])
        assert bytes(result['source']) == REPORT.TEXT
        assert len(result['following']) == 5
    print(case[0], differences, flush=True)
assert len(observations) == 40
assert not any(row['differences'] for row in observations), [
    (row['label'], row['differences']) for row in observations if row['differences']]
print('Raw interrupt: 40 Main/Native PTY pairs matched', flush=True)
