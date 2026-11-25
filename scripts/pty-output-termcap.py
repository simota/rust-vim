#!/usr/bin/env python3
"""固定Vimと出力termcap値の照会、代入、補完を比較する。"""
import importlib.util
import json
import os
from pathlib import Path

source = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', source)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_OUTPUT_TERMCAP_PTY', report.ROOT / 'target/output-termcap-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'alpha\nnext\nlast\n'
cancel = [b'\x1b\x0c']
cases = [
    ('colors', b'', b':set t_Co?\r', []),
    ('clear', b'', b':set t_cl?\r', []),
    ('bracket-clear', b'', b':set <t_cl>?\r', []),
    ('modified-value', b':setlocal t_cl=CAP\r', b':setglobal t_cl?\r', []),
    ('string-operators', b':set t_cl=ABC t_cl^=P t_cl+=Z t_cl-=BC\r', b':set t_cl?\r', []),
    ('default-restore', b':set t_cl=CAP t_cl&vim\r', b':set t_cl?\r', []),
    ('global-restore', b':setglobal t_cl=CAP\r', b':setlocal t_cl< | set t_cl?\r', []),
    ('empty-value', b':set t_cl=\r', b':set t_cl?\r', []),
    ('complete-colors', b'', b':set t_Co=', [b'\t', *cancel]),
    ('complete-clear', b'', b':set t_cl=', [b'\t', *cancel]),
    ('complete-bracket-clear', b'', b':set <t_cl>=', [b'\t', *cancel]),
    ('complete-custom', b':set t_cl=CAP\\ VALUE\r', b':set t_cl+=', [b'\t', *cancel]),
    ('unset-capability', b'', b':set t_da?\r', []),
    ('unknown-name', b'', b':set t_XX?\r', []),
    ('custom-clear', b':set t_cl=\x16\x1b[1;1H\x16\x1b[0J\r', b'\x0c', []),
    ('reset-clear', b':set t_cl=\x16\x1b[1;1H\x16\x1b[0J t_cl&\r', b'\x0c', []),
    ('empty-clear', b':set t_cl=\r', b'\x0c', []),
    ('star-lazy-output-name', b':set t_cl=\r', b':set <*t_cl>?\r', [b':set t_cl?\r']),
    ('star-custom-output-name', b':set <*t_cl>=INPUT\r', b':set <*t_cl>?\r', [b':set t_cl?\r']),
    ('star-reset-output-name', b':set <*t_cl>=INPUT <*t_cl>&\r', b':set <*t_cl>?\r', [b':set t_cl?\r']),
    ('star-cleared-input', b':set t_ku=\r', b':set <*t_ku>?\r', [b':set t_ku?\r']),
    ('star-default-input', b'', b':set <*t_F3>?\r', [b':set t_F3?\r']),
    ('star-unknown', b'', b':set <*t_zz>?\r', []),
    ('star-unknown-color-count', b'', b':set <*t_Co>?\r', []),
    ('star-unknown-silent', b'', b':silent set <*t_zz>?\r', []),
    ('star-unknown-suppressed', b'', b':silent! set <*t_zz>? | 2\r', []),
    ('star-known-modifier', b':set t_ku=\r', b':set <C-t_ku>?\r', [b':set t_ku?\r']),
    ('star-extra-identifier', b':set t_ku=\r', b':set <*t_kuTail>?\r', [b':set t_ku?\r']),
    ('star-unknown-raw', b'', b':set <*t_\xffx>?\r', []),
]
for key in (b'\xffx', b'x\xff', 'é'.encode()):
    cases.append((
        'star-raw-' + key.hex(), b':set <t_' + key + b'>=ABC\r',
        b':set <*t_' + key + b'>?\r', [b':set <t_' + key + b'>?\r'],
    ))
rows = []
for name, setup, command, follow in cases:
    case = {'name': name}
    for side, native in [('native', True), ('rust', False)]:
        case[side] = report.observe((name, original, setup, command, False), b'', native,
                                    following=follow, settle_command_escape=False)
    fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
    case['differences'] = [field for field in fields if case['native'][field] != case['rust'][field]]
    if name in ('custom-clear', 'reset-clear', 'empty-clear'):
        expected = name == 'custom-clear'
        for side in ('native', 'rust'):
            custom = b'\x1b[1;1H\x1b[0J' in bytes(case[side]['raw'])
            assert custom == expected or side == 'rust', (name, custom)
            if custom != expected:
                case['differences'].append(side + ' clear capability')
    rows.append(case)
    output.write_text(json.dumps(rows))
    print(name, case['differences'], flush=True)
assert not any(case['differences'] for case in rows)
print(f'Output termcap: {len(rows)} Native/Main PTY pairs matched', flush=True)
