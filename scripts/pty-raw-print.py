#!/usr/bin/env python3
"""Compare raw :print screens, acknowledgements and saved bytes with Vim."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil

root = Path(__file__).resolve().parents[1]
vim = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
os.environ['PATH'] = str(vim.parent) + os.pathsep + os.environ['PATH']
output = Path(os.environ.get('RV_RAW_PRINT_PTY_OBSERVATIONS', root / 'target/raw-print-pty.json'))
spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
sources = [vim, Path(report.BINARY), Path(report.SCREEN), Path(__file__), Path(spec.origin)]
before = {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in sources}

fixtures = [
    ('ascii', b'A  B\nlast\n', b':p\r'),
    ('raw-high', b'A\xffB\nlast\n', b':p\r'),
    ('raw-combining', b'A\x80\xcc\x81B\nlast\n', b':p\r'),
    ('c1', 'ab\u0085cd\nlast\n'.encode(), b':p\r'),
    ('overlong-ascii', b'A\xc0\xaaB\nlast\n', b':p\r'),
    ('raw-tab', b'\t\xc3\xbf\xff\tX\nlast\n', b':p\r'),
    ('range', b'A\xffB\n\x80end\nlast\n', b':%p\r'),
    ('global', b'A\xffB\n\x80end\nlast\n', b':g/^/p\r'),
    ('raw-c1-comb-pair', b'A\x80\xcc\x81\xcc\xa3B\nlast\n', b':p\r'),
    ('valid-c1-comb', 'A\u0080\u0301B\nlast\n'.encode(), b':p\r'),
    ('raw-printable-comb', b'A\xff\xcc\x81B\nlast\n', b':p\r'),
    ('valid-printable-comb', 'Aÿ\u0301B\nlast\n'.encode(), b':p\r'),
    ('leading-comb', '\u0301B\nlast\n'.encode(), b':p\r'),
    ('raw-c1-comb-tab', b'A\x80\xcc\x81\tB\nlast\n', b':p\r'),
    ('valid-c1-comb-tab', 'A\u0080\u0301\tB\nlast\n'.encode(), b':p\r'),
    ('raw-printable-comb-tab', b'A\xff\xcc\x81\tB\nlast\n', b':p\r'),
    ('leading-comb-tab', '\u0301\tB\nlast\n'.encode(), b':p\r'),
]
margin_profiles = [
    ('raw-c1', b'\x80', b'B'),
    ('valid-c1', b'\xc2\x85', b'B'),
    ('raw-c1-end', b'\x80', b''),
    ('raw-c1-pair', b'\x80\x81', b'B'),
    ('raw-c1-mark', b'\x80\xcc\x81', b'B'),
    ('valid-c1-mark', b'\xc2\x80\xcc\x81', b'B'),
]
fixtures.extend(
    (f'{profile}-{column}', b'x' * column + payload + suffix + b'\nlast\n', b':p\r')
    for profile, payload, suffix in margin_profiles
    for column in range(74, 81)
)
commands = [('range', b':%p\r'), ('first', b':1p | 2p\r'), ('second', b':2p | 1p\r')]
fixtures.extend(
    (f'{label}-{profile}-{column}', b'x' * column + payload + b'B\nlast\n', command)
    for label, command in commands
    for profile, payload in [('raw', b'\x80'), ('valid-mark', b'\xc2\x80\xcc\x81')]
    for column in range(75, 80)
)
rows = []
for name, body, command in fixtures:
    case = (name, body, b':edit! ++bin %\r', command, False)
    result = {}
    for side, native in [('native', True), ('rust', False)]:
        result[side] = report.observe(case, b'', native, startup_ready=lambda screen: screen['rows'][4] == '~')
        assert bytes(result[side]['source']) == body and bytes(result[side]['saved']) == body
    differences = [key for key in ['post', 'acknowledged', 'source', 'saved', 'exit', 'restored']
                   if result['native'][key] != result['rust'][key]]
    rows.append({'name': name, **result, 'differences': differences})
    print(name, differences, flush=True)
assert before == {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in sources}
output.parent.mkdir(parents=True, exist_ok=True)
output.write_text(json.dumps({'inputs': before, 'observations': rows}))
assert len(rows) == 89
assert not any(row['differences'] for row in rows)
print(f'Raw print: {len(rows)} paired PTY cases matched Vim')
