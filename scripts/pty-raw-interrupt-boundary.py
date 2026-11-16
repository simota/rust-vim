#!/usr/bin/env python3
"""Nativeのui/typebuf先読み、mapping/macro拡張後のphysical read境界を比較する。"""
import importlib.util
import json
from pathlib import Path
SPEC = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
REPORT.OTHER = b'unused\n'
observations = []
cases = [(str(count), count, REPORT.TEXT, b':set noro\r',
          REPORT.TEXT if count < 8191 else b'\nnext\nlast\n', None)
         for count in [4095, 4096, 8191]]
for profile, prelude, deleted in [
    ('literal', b':set noro\r', 66),
    ('mapping', b':set noro\r:nmap Q ' + b'l' * 300 + b'\rQ\x0c', 71),
    ('macro', b':set noro\rqallq50@a\x0c', 71),
]:
    original = b'a' * 10000 + b'\nnext\nlast\n'
    for count in [4096, 4176, 4224]:
        expected = b'a' * (10000 - (0 if count == 4096 else deleted)) + b'\nnext\nlast\n'
        cases.append((profile + '-' + str(count), count, original, prelude, expected,
                      lambda screen: screen['rows'][0] == 'a' * 80))
for label, count, original, prelude, expected, ready in cases:
    case = (label, original, prelude, b'x' * count + b'\x03', False)
    prompt = ('Type  :qa!  and press <Enter> to abandon all changes and exit Vim'
              if expected != original else 'Type  :qa  and press <Enter> to exit Vim')
    def completed(screen):
        return screen['rows'][-1] == prompt
    native = REPORT.observe(case, b'', True, startup_ready=ready, ready=completed)
    actual = REPORT.observe(case, b'', False, startup_ready=ready, ready=completed)
    differences = [key for key in ['saved', 'source', 'exit', 'restored', 'post', 'acknowledged']
                   if native[key] != actual[key]]
    observations.append({'label': label, 'count': count, 'native': native, 'rust': actual, 'differences': differences})
    (REPORT.ROOT / 'target/raw-interrupt-boundary-pty.json').write_text(json.dumps({
        'vim_version': REPORT.VERSION, 'observations': observations}))
    for result in [native, actual]:
        assert bytes(result['saved']) == expected, (count, result['native'], result['saved'])
        assert bytes(result['source']) == original
    print(count, differences, flush=True)
assert len(observations) == 12
assert not any(row['differences'] for row in observations)
print('Raw interrupt boundaries: 12 Main/Native PTY pairs matched', flush=True)
