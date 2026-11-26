#!/usr/bin/env python3
"""過長UTF-8でNULを受け取った後の端末入力順をVim 8.2と比較する。"""
import importlib.util
import json
import os
from pathlib import Path

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
assert 'Big version without GUI' in report.VERSION

output = Path(os.environ.get('RV_OVERLONG_NUL_PTY', 'target/overlong-nul-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('overlong-nul-native.json').read_text(encoding='utf-8'))
rows = []
original = b'alpha\nnext\nlast\n'
for name, setup, inputs in [
    ('coalesced', b'', [b'\xc0\x80=ABC', b'Z', b'Y']),
    ('split-after-nul', b'', [b'\xc0\x80', b'=ABC', b'Z', b'Y']),
    ('split-within-nul', b'', [b'\xc0', b'\x80=ABC', b'Z']),
    ('long-direct-read', b'', [b'\xc0\x80ABC', b'Z' + b'q' * 100]),
    ('three-byte-nul', b'', [b'\xe0\x80\x80ABC', b'Z!']),
    ('literal-nul', b'', [b'\x00ABC', b'Z!']),
    ('overlong-nonzero', b'', [b'\xc1\x81ABC', b'Z!']),
    ('direct-key-no-mapping', b':cnoremap Z ZZ\r', [b'\xc0\x80A', b'Z', b'Z']),
    ('direct-termcode', b'', [b'\xc0\x80A', b'\x1b[D', b'Z']),
    ('direct-utf8', b'', [b'\xc0\x80A', b'\xc3\xa9X', b'Z']),
    ('direct-split-termcode', b'', [b'\xc0\x80A', b'\x1b[', b'D', b'Z']),
    ('direct-split-utf8', b'', [b'\xc0\x80A', b'\xc3', b'\xa9X', b'Z']),
    ('direct-timeout', b':set ttimeout ttimeoutlen=100\r', [b'\xc0\x80', b'\x1b', b'j']),
    ('direct-interrupt', b'', [b'\xc0\x80A', b'\x03Z', b'j']),
    ('direct-zero-completes', b'', [b'\xc0\x80R', b'\xc0\x80Z', b'Q']),
    ('direct-zero-custom-wildcharm', b':set wildcharm=29\r', [b'\xc0\x80R', b'\xc0\x80Z', b'Q']),
    ('direct-literal-nul', b'', [b'\xc0\x80R', b'\x00Z', b'Q']),
    ('direct-three-byte-zero', b'', [b'\xc0\x80R', b'\xe0\x80\x80Z', b'Q']),
    ('direct-interior-80', b'', [b'\xc0\x80R', b'\xe4\x80\x81Z', b'Q']),
    ('direct-final-80', b'', [b'\xc0\x80R', b'\xe4\xb8\x80Z', b'Q']),
    ('direct-interior-80-partial', b'', [b'\xc0\x80R', b'\xe4\x80', b'Q']),
    ('direct-interior-nul', b'', [b'\xc0\x80R', b'\xe4\x00Z', b'Q']),
    ('direct-final-nul', b'', [b'\xc0\x80R', b'\xe4\xb8\x00Z', b'Q']),
    ('direct-outside-unicode', b'', [b'\xc0\x80R', b'\xf4\x91\x81\x81Z', b'Q']),
    ('direct-legacy-six-byte', b'', [b'\xc0\x80R', b'\xfd\xbf\xbf\xbf\xbf\xbfZ', b'Q']),
]:
    row = {'name': name}
    for side, native in [('native', True), ('rust', False)]:
        result = report.observe((name, original, setup, b':set t_', False), b'', native,
                                following=inputs, cleanup=b'\x1b\x1b', settle_command_escape=False)
        assert bytes(result['saved']) == bytes(result['source']) == original
        assert result['exit'] == 0 and result['restored']
        row[side] = result
    row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'saved', 'restored']
                          if row['native'][key] != row['rust'][key]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(name, row['differences'], flush=True)
    expected = fixed.pop(row['name'])
    for editor in ('native', 'rust'):
        state = {field: row[editor][field] for field in ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')}
        assert state == expected, ('fixed overlong-nul', row['name'], editor, expected, state)

assert len(rows) == 25 and not any(row['differences'] for row in rows)
assert not fixed, ('unused fixed terminal observations', list(fixed))
