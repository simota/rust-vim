#!/usr/bin/env python3
"""固定Vimとpastetoggleの変換、照会と入力を比較する。"""
import importlib.util
import json
import os
from pathlib import Path

path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', path)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'placeholder\n'
source = b'alpha\nnext\nlast\n'
f2 = b'\x1bOQ'
cases = [
    ('normal-f2', b':set et pt=<F2>\r', f2, [b'i\t',f2,b'\t',b'\x1b\x0c']),
    ('insert-f2', b':set et pt=<F2>\r', b'i', [f2,b'\t',f2,b'\t',b'\x1b\x0c']),
    ('normal-literal-sequence', b':set et pt=jk\r', b'j', [b'k', b'jk', b'\x0c']),
    ('insert-literal-sequence', b':set et pt=jk\r', b'i', [b'j',b'k',b'\t',b'jk',b'\t',b'\x1b\x0c']),
    ('insert-sequence-mismatch', b':set pt=jk\r', b'i', [b'j',b'x',b'\x1b\x0c']),
    ('insert-sequence-mapped', b':inoremap X jk\r:set pt=jk\r', b'i', [b'X',b'\x1b\x0c']),
    ('insert-mapping-overlap', b':inoremap jk X\r:set pt=jk\r', b'i', [b'jk',b'\x1b\x0c']),
    ('command-literal-sequence', b':set pt=jk\r', b':', [b'jk',b'\x1b\x0c']),
    ('query-special', b':set pt=<F2><C-F>\r', b':set pt?\r', []),
    ('query-literal', b':set pt=<lt>F2>\r', b':set pastetoggle?\r', []),
    ('query-modifier', b':setlocal pt=<C-Space><C-Left>\r', b':setglobal pt?\r', []),
    ('complete-special', b':set pt=<F2><C-F>\r', b':set pt=', [b'\t',b'\x1b\x0c']),
    ('operator-removal', b':set pt=<F2><C-F> pt-=<F2>\r', b':set pt?\r', []),
    ('operator-append', b':set pt=jk pt+=<F2> pt^=<Esc>\r', b':set pt?\r', []),
    ('quoted-toggle', b':set pt=<F2>\r', b'i', [b'\x16',f2,b'\x1b\x0c']),
]
records = []
out = Path(os.environ.get('RV_TOGGLE_PROBE', report.ROOT / 'target/pastetoggle-pty.json'))
out.parent.mkdir(parents=True, exist_ok=True)
for name, setup, keys, follow in cases:
    case = {'name': name}
    for side, native in [('native', True), ('rust', False)]:
        case[side] = report.observe((name, source, setup, keys, False), b'', native,
                                    following=follow, settle_command_escape=False)
    fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
    case['differences'] = [key for key in fields if case['native'][key] != case['rust'][key]]
    records.append(case)
    out.write_text(json.dumps(records))
    print(name, case['differences'], flush=True)
assert len(records) == len(cases) and not any(case['differences'] for case in records)
print(f'Paste toggle: {len(records)} Native/Main PTY pairs matched', flush=True)
