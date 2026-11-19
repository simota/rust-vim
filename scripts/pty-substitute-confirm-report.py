#!/usr/bin/env python3
"""確認付き置換の件数、印字と完了待ちを固定Vimの端末表示と比較する。"""
import importlib.util
import json
import os
from pathlib import Path
import sys

sys.dont_write_bytecode = True
output = Path(os.environ.get("RV_CONFIRM_REPORT_OBSERVATIONS", "target/substitute-confirm-report-pty.json"))
output.parent.mkdir(parents=True, exist_ok=True)
spec = importlib.util.spec_from_file_location('report', Path('scripts/pty-global-read-report.py').resolve())
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
four = b'alpha\nold\nold\nold\nold\n'
three = b'alpha\nold\nold\nold\n'
one = b'alpha\nold\n'
cases = [
    ('default-a', four, 2, 'gc', [b'a']),
    ('default-y', three, 2, 'gc', [b'y', b'y', b'y']),
    ('quit-after-three', four, 2, 'gc', [b'y', b'y', b'y', b'q']),
    ('last-after-two', four, 2, 'gc', [b'y', b'y', b'l']),
    ('escape-after-three', four, 2, 'gc', [b'y', b'y', b'y', b'\x1b'] + [b''] * 5),
    ('threshold-exact', three, 3, 'gc', [b'a']),
    ('threshold-over', four, 3, 'gc', [b'a']),
    ('singleton', one, 0, 'gc', [b'y']),
    ('unchanged', one, 0, 'gc', [b'n']),
    ('print', four, 2, 'gcp', [b'a']),
    ('print-number', four, 2, 'gc#', [b'a']),
    ('print-below-threshold', three, 3, 'gcp', [b'a']),
    ('print-list', three, 2, 'gcl', [b'a']),
    ('print-bar-number', four, 2, 'gcp | set nu', [b'a']),
    ('bar-query', four, 2, 'gc | set sw?', [b'a']),
    ('interrupt-before', four, 2, 'gc', [b'\x03']),
    ('interrupt-count', four, 2, 'gc', [b'y', b'y', b'y', b'\x03']),
    ('interrupt-with-tail', four, 2, 'gc | set nu', [b'y', b'y', b'y', b'\x03']),
    ('interrupt-print', four, 2, 'gcp', [b'y', b'y', b'y', b'\x03']),
    ('interrupt-same-line', b'alpha\nold old old old\n', 2, 'gc', [b'y', b'y', b'y', b'\x03']),
    ('interrupt-print-below-threshold', four, 2, 'gcp', [b'y', b'\x03']),
    ('bar-number', four, 2, 'gc | set nu', [b'a']),
]
cases = [
    (name, original, f':set report={threshold}\r'.encode(), f':%s/old/new/{suffix}\r'.encode(), keys)
    for name, original, threshold, suffix, keys in cases
]
single_line = b'alpha\nold old old old\n'
mapped = b':nnoremap Q :%s/old/new/gc<CR>'
cases += [
    ('mapped-typed-a', single_line, mapped + b'\r', b'Q', [b'a']),
    ('mapped-typed-y', single_line, mapped + b'\r', b'Q', [b'y'] * 4),
    ('mapped-queued-a', single_line, mapped + b'a\r', b'Q', [b'']),
    ('mapped-queued-a-many-lines', four, mapped + b'a\r', b'Q', [b'']),
    ('mapped-typed-interrupt', single_line, mapped + b'\r', b'Q', [b'y'] * 3 + [b'\x03']),
]
long_command = b':%s/old/' + b'x' * 48
wrapped_cases = [
    ('wrapped-wide-control', long_command + b'/gc\r', [b'a'], 80),
    ('wrapped-all', long_command + b'/gc\r', [b'a'], 40),
    ('wrapped-print', long_command + b'/gcp\r', [b'a'], 40),
    ('wrapped-mixed', long_command + b'/gc\r', [b'n', b'y', b'q'], 40),
    ('wrapped-interrupt', long_command + b'/gc\r', [b'y', b'\x03'], 40),
    ('wrapped-following-ex', long_command + b'/gc | set nu\r', [b'a'], 40),
    ('wrapped-utf8-columns', (':%s/old/' + '界' * 24 + '/gc\r').encode(), [b'a'], 40),
    ('wrapped-exact-width', b':%s/old/' + b'x' * 29 + b'/gc\r', [b'q'], 40),
    ('wrapped-before-width', b':%s/old/' + b'x' * 28 + b'/gc\r', [b'q'], 40),
]
cases = [(*case, 80) for case in cases]
cases.extend((name, four, b'', command, keys, width)
             for name, command, keys, width in wrapped_cases)
rows = []
for name, original, setup, command, keys, width in cases:
    case = (name, original, setup, command, False)
    follow = keys + [lambda screen: b'\r' if 'Press ENTER' in screen['rows'][-1] else b'', b'\x0c']
    results = {side: report.observe(case, b'', native, following=follow,
                                    settle_command_escape=False, initial_size=(24, width))
               for side, native in [('native', True), ('rust', False)]}
    fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
    differences = [key for key in fields if results['native'][key] != results['rust'][key]]
    for result in results.values():
        assert bytes(result['source']) == original and result['exit'] == 0 and result['restored']
    rows.append({'name': name, 'differences': differences, **results})
    output.write_text(json.dumps(rows))
    print(name, differences, *(value['following'][len(keys) - 1]['screen']['rows'][-1] for value in results.values()), flush=True)

assert len(rows) == 36 and all(not row["differences"] for row in rows)
