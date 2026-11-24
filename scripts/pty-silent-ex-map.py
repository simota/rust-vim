#!/usr/bin/env python3
"""Exのsilent修飾とマッピング照会を固定Vimの実端末と比較する。"""
import importlib.util
import json
import os
from pathlib import Path

observer_path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('observer', observer_path)
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
observer.OTHER = b'unused\n'

body = b'first\nsecond\nthird\n'
edited = body[1:]
global_map = b':nnoremap Q 0x\r'
local_map = global_map + b':nmap <buffer> Q l\r'
cases = [
    ('define', b'', b':silent nnoremap Q 0x', [b'Q'], edited),
    ('define-bang', b'', b':sil! nnoremap Q 0x | set report?', [b'Q'], edited),
    ('definition-tail', b'', b':silent nnoremap Q 0x | normal Q', [], edited),
    ('query-one', global_map, b':silent nmap Q', [], body),
    ('query-many', global_map + b':nmap W l\r', b':silent nmap | set report?', [], body),
    ('query-missing', b'', b':silent nmap Z | set report?', [], body),
    ('query-between-print', global_map, b':1p | silent nmap Q | 2p', [b'j'], body),
    ('remove', global_map, b':silent nunmap Q|nmap Q', [], body),
    ('missing', b'', b':silent nunmap Q | set report?', [], body),
    ('missing-bang', b'', b':silent! nunmap Q | set report?', [], body),
    ('clear', global_map, b':silent nmapclear | nmap Q', [], body),
    ('invalid-clear', global_map, b':silent nmapclear nope | set report?', [], body),
    ('invalid-clear-bang', global_map, b':silent! nmapclear nope | nmap Q', [], body),
    ('unique', global_map, b':silent nmap <unique> Q l | set report?', [b'Q'], edited),
    ('unique-bang', global_map, b':silent! nmap <unique> Q l | set report?', [b'Q'], edited),
    ('invalid-bang', global_map, b':silent! nmap! Q l | set report?', [b'Q'], edited),
    ('visible-rhs', b'', b':silent nmap Q :visible', [b'Q', b'\x1b'], body),
    ('silent-rhs', b'', b':silent nmap <silent> Q :visible', [b'Q', b'\x1b'], body),
    ('prior-error', global_map, b':1p | silent nunmap Z | set report?', [], body),
    ('prior-quiet-error', global_map, b':1p | silent! nunmap Z | 2p', [], body),
    ('query-local', local_map, b':silent nmap <buffer> Q | set report?', [b'Q'], body),
    ('remove-local', local_map, b':silent nunmap <buffer> Q|nmap Q', [b'Q'], edited),
    ('clear-local', local_map, b':silent nmapclear <buffer> | set report?', [b'Q'], edited),
    ('matched-query-overwrites', global_map, b':nmap <special><unique> Q', [b'j', b'\x0c'], body),
    ('missing-query-clears', global_map, b':nmap <unique><nowait><buffer> Z', [b'j', b'\x0c'], body),
]
for name, rhs in [
    ('query', b'nmap Q'),
    ('set', b'set number'),
    ('option-query', b'set report?'),
    ('missing', b'nunmap Z'),
    ('missing-with-tail', b'nunmap Z<Bar>set number'),
    ('unique', b'nmap <unique> Q l'),
    ('unknown-command', b'invalidcommand'),
    ('print-before-error', b'1p<Bar>nunmap Z'),
    ('substitute-error', b's/zz/X/'),
    ('nested', b'silent normal W'),
    ('invalid-bang', b'nmap! Q 0x'),
]:
    setup = b':nmap W :nunmap Z<CR>\r:nmap Q :' + rhs + b'<CR>\r'
    for modifier in (b'silent', b'silent!'):
        label = f'normal-{name}-{modifier.decode()}'
        cases.append((label, setup, b':' + modifier + b' normal Q', [b'j', b'\x0c'], body))
cases += [
    ('normal-padded', b':nmap Q :nunmap Z<CR>\r', b':silent normal ' + b' ' * 60 + b'Q', [b'j', b'\x0c'], body),
    ('normal-motion', b':nmap Q :nunmap Z<CR>\r', b':silent normal lQ', [b'j', b'\x0c'], body),
]
widths = {}
setup = b':nmap Q :nunmap Z<CR>\r'
for width, padding in [(80, 65), (80, 70), (80, 100), (80, 145), (80, 210), (80, 330),
                       (42, 31), (42, 70), (32, 18), (32, 55)]:
    modifiers = (b'silent', b'silent!') if width == 80 and padding <= 100 else (b'silent',)
    for modifier in modifiers:
        name = f'normal-wrap-outer-{modifier.decode()}-{width}-{padding}'
        widths[name] = width
        command = b':' + modifier + b' normal ' + b' ' * padding + b'Q'
        cases.append((name, setup, command, [b'j', b'\x0c'], body))
setup = b':nmap Q :nunmap Z<Bar>set ' + b' ' * 79 + b'number<CR>\r'
for modifier in (b'silent', b'silent!'):
    name = f'normal-wrap-inner-{modifier.decode()}'
    cases.append((name, setup, b':' + modifier + b' normal Q', [b'j', b'\x0c'], body))
cases += [
    ('map-bar-backslash', b'', b':nmap Q :set nu\\|set report=9<CR>', [b'Q'], body),
    ('map-bar-separator', b':set cpo+=b\r', b':nmap Q l\\|set nu', [], body),
    ('map-bar-ctrl-v', b':set cpo+=b\r', b':nmap Q :set nu\x16\x16|set report=9<CR>', [b'Q'], body),
    ('mapclear-comment', b':nnoremap w 0x\r', b':nmapclear " comment | set nu', [b'w'], body),
]

output = Path(os.environ.get('RV_SILENT_EX_MAP_OBSERVATIONS', observer.ROOT / 'target/silent-ex-map-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
fields = ('during', 'post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
results = []
for name, prelude, command, following, expected in cases:
    case = (name, body, prelude, command + b'\r', False)
    native, rust = [observer.observe(case, b'', use_native, following=following, disable_viminfo=True,
                                     initial_size=(24, widths.get(name, 80)))
                    for use_native in (True, False)]
    differences = [field for field in fields if native[field] != rust[field]]
    results.append({'name': name, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps({'vim_version': observer.VERSION, 'observations': results}))
    for result in (native, rust):
        assert bytes(result['saved']) == expected and bytes(result['source']) == body, name
        assert result['exit'] == 0 and result['restored'], name
    print(name, differences, flush=True)
assert not any(row['differences'] for row in results)
print(f'Silent Ex mapping: {len(results)} Native/Main PTY pairs matched', flush=True)
