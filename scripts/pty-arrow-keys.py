#!/usr/bin/env python3
"""矢印の編集/mapping/macro/コマンド行cursorを固定Nativeの全画面と保存へ比較する。"""
import importlib.util
import json
from pathlib import Path

SPEC = importlib.util.spec_from_file_location('read_report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
REPORT.OTHER = b'unused\n'
LEFT, RIGHT, UP, DOWN = [b'\x1bO' + c for c in [b'D', b'C', b'A', b'B']]
TEXT = b'abcdef\nnext\nlast\n'
fixtures = [
    ('normal-left', b'll' + LEFT + b'x', b'acdef'),
    ('normal-right', b'l' + RIGHT + b'x', b'abdef'),
    ('normal-up', b'j' + UP + b'x', b'bcdef'),
    ('normal-down', DOWN + b'x', b'abcdef\next'),
    ('operator-right', b'd' + RIGHT, b'bcdef'),
    ('visual-right', b'v' + RIGHT + b'd', b'cdef'),
    ('insert-left', b'A' + LEFT + b'Z\x1b', b'abcdeZf'),
    ('insert-right', b'i' + RIGHT + b'Z\x1b', b'aZbcdef'),
    ('insert-up', b'jA' + UP + b'Z\x1b', b'abcdZef'),
    ('insert-down', b'A' + DOWN + b'Z\x1b', b'abcdef\nnextZ'),
    ('undo-segment', b'iX' + RIGHT + b'Y\x1bu', b'Xabcdef'),
    ('undo-all', b'iX' + RIGHT + b'Y\x1buu', b'abcdef'),
    ('dot-segment', b'iX' + RIGHT + b'Y\x1b.', b'XaYYbcdef'),
    ('failed-left-count', b'3i' + LEFT + b'X\x1b', b'XXXabcdef'),
    ('moved-left-count', b'3iX' + LEFT + b'Y\x1b', b'YXabcdef'),
    ('moved-no-edit', b'iX' + LEFT + b'\x1b.', b'XXabcdef'),
    ('macro', b'qaiX' + RIGHT + b'Y\x1bq@a', b'XaXYYbcdef'),
    ('operation-end', b'iX' + RIGHT + b'\x1b`]x', b'Xbcdef'),
    ('last-insert', b'iX' + RIGHT + b'\x1b`^x', b'Xacdef'),
    ('command-left', b':set report=10' + LEFT + LEFT + b'2\r', b'abcdef'),
]
cases = []
for label, command, edited in fixtures:
    expected = edited + (b'\nlast\n' if label in ['normal-down', 'insert-down'] else b'\nnext\nlast\n')
    cases.append((label, TEXT, b':set noro\r', command, expected, []))
for label, prelude, command, expected in [
    ('letter-isolation', b':nmap h x\r', b'll' + LEFT + b'x', b'acdef\nnext\nlast\n'),
    ('arrow-lhs', b':nnoremap <Left> x\r', LEFT, b'bcdef\nnext\nlast\n'),
    ('arrow-rhs', b':nnoremap Q iX<Right>Y<Esc>\r', b'Q', b'XaYbcdef\nnext\nlast\n'),
    ('macro-remap', b':nmap <Right> l\r', b'qal' + RIGHT + b'xq@a', b'abde\nnext\nlast\n'),
    ('escape-a-after-arrow', b'', b'iX' + RIGHT + b'\x1ba\x1bu', TEXT),
]:
    cases.append((label, TEXT, b':set noro\r' + prelude, command, expected, []))
cases.append(('command-cursor', TEXT, b':set noro\r', b':set report=10', TEXT,
              [LEFT, LEFT, b'2', RIGHT, b'\r', b'\x0c']))
cases.append(('command-wide', TEXT, b':set noro\r', ":set report=界e\u0301X".encode(), TEXT,
              [LEFT, LEFT, LEFT, b'\x7f', b'Z', b'\x1b', b'\x0c']))
cases.append(('alt-atom-after-arrow', TEXT, b':set noro\r', b'iX' + RIGHT + b'\x1ba\x1bu', b'Xabcdef\nnext\nlast\n', []))
cases.append(('alt-atom-dot', TEXT, b':set noro\r', b'iX' + RIGHT + b'\x1ba\x1bu', 'Xaábcdef\nnext\nlast\n'.encode(), [b'.']))
for bs in [b'\x08', b'\x7f']:
    cases.append(('arrow-bs-' + bs.hex(), TEXT, b':set noro bs=\r', b'iX' + RIGHT + bs + b'\x1b', b'Xabcdef\nnext\nlast\n', []))
    cases.append(('arrow-bs-dot-' + bs.hex(), TEXT, b':set noro bs=\r', b'iX' + RIGHT + bs + b'\x1b', b'XXabcdef\nnext\nlast\n', [b'.']))
observations = []
for label, original, prelude, command, expected, following in cases:
    case = (label, original, prelude, command, False)
    codes = [([242, 225], [27, 97])] if label.startswith('alt-atom') else ()
    native = REPORT.observe(case, b'', True, following=following, terminal_codes=codes)
    actual = REPORT.observe(case, b'', False, following=following, terminal_codes=codes)
    differences = [key for key in ['saved', 'source', 'exit', 'restored', 'post', 'acknowledged']
                   if native[key] != actual[key]]
    for index, (n, a) in enumerate(zip(native['following'], actual['following'])):
        if n['screen'] != a['screen']:
            differences.append(f'following.{index}')
    observations.append({'label': label, 'native': native, 'rust': actual, 'differences': differences})
    (REPORT.ROOT / 'target/arrow-keys-pty.json').write_text(json.dumps({
        'vim_version': REPORT.VERSION, 'observations': observations}))
    for result in [native, actual]:
        assert bytes(result['saved']) == expected, (label, result['native'], result['saved'])
        assert bytes(result['source']) == original
    print(label, differences, flush=True)
assert len(observations) == 33
assert not any(row['differences'] for row in observations), [
    (row['label'], row['differences']) for row in observations if row['differences']]
print('Arrow keys: 33 Main/Native PTY pairs matched', flush=True)
