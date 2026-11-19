#!/usr/bin/env python3
"""固定Vimとpasteによる挿入、マッピング、設定の復元を比較する。"""
import importlib.util
import json
import os
from pathlib import Path

module = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', module)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'

output = Path(os.environ.get('RV_PASTE_PTY_OBSERVATIONS',
                             report.ROOT / 'target/paste-option-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'alpha\nnext\nlast\n'
cases = [
    ('mode-and-tab', b':set et paste\r', b'i\t', [b'\x1b\x0c'], b'\talpha\nnext\nlast\n'),
    ('insert-mapping', b':inoremap X Y\r:set paste\r', b'iX', [b'\x1b\x0c'], b'Xalpha\nnext\nlast\n'),
    ('command-mapping', b':cnoremap Z Y\r:set paste\r', b':Z', [b'\x1b\x0c'], original),
    ('normal-mapping', b':nnoremap Q x\r:set paste\r', b'Q', [], b'lpha\nnext\nlast\n'),
    ('disable-wrapping', b':set tw=6 paste\r', b'A one two three', [b'\x1b\x0c'],
     b'alpha one two three\nnext\nlast\n'),
    ('restore-wrap', b':set tw=6 paste nopaste\r', b'A one two three', [b'\x1b\x0c'],
     b'alpha\none\ntwo\nthree\nnext\nlast\n'),
    ('restore-expansion', b':set et paste\r:setlocal nopaste\r', b'i\t', [b'\x1b\x0c'],
     b'        alpha\nnext\nlast\n'),
    ('mapping-resumes', b':inoremap X Y\r:set paste nopaste\r', b'iX', [b'\x1b\x0c'],
     b'Yalpha\nnext\nlast\n'),
    ('new-buffer-in-paste', b':set et tw=6 paste\r:enew\r', b'i\talpha one two',
     [b'\x1b\x0c'], b'        alpha one two\n'),
    ('reapply-paste', b':set et tw=6 paste\r:setlocal et tw=6\r:set paste\r',
     b'i\talpha one two', [b'\x1b\x0c'], b'\talpha one twoalpha\nnext\nlast\n'),
    ('readonly-insert', b':set ro paste\r', b'iX', [b'\x1b\x0c'], b'Xalpha\nnext\nlast\n'),
]
records = []
for name, setup, command, following, saved in cases:
    case = {'name': name, 'expected_saved': list(saved)}
    for side, native in [('native', True), ('rust', False)]:
        case[side] = report.observe(
            (name, original, setup, command, name == 'readonly-insert'), b'', native, following=following,
            settle_command_escape=False,
        )
    fields = ('during', 'post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
    case['differences'] = [key for key in fields if case['native'][key] != case['rust'][key]]
    for side in ('native', 'rust'):
        if case[side]['saved'] != list(saved):
            case['differences'].append(f'{side} saved bytes')
    records.append(case)
    output.write_text(json.dumps(records))
    print(name, case['differences'], flush=True)
assert not any(case['differences'] for case in records)
print(f'Paste option: {len(records)} Native/Main PTY pairs matched', flush=True)
