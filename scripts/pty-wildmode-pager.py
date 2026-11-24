#!/usr/bin/env python3
"""長い補完候補一覧のページ操作とコマンド行への復帰を比較する。"""
import importlib.util
import json
import os
from pathlib import Path
import tempfile

module = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', module)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_WILDMODE_PAGER_OBSERVATIONS',
                             report.ROOT / 'target/wildmode-pager-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'alpha\nnext\nlast\n'
cases = [
    ('quit-list', 36, 'list', 'more', [b'\t', b'q', b'\t']),
    ('quit-list-and-full', 36, 'list:full', 'more', [b'\t', b'q', b'\t']),
    ('next-page', 36, 'list', 'more', [b'\t', b' ', b'\t']),
    ('next-line-and-end', 36, 'list:full', 'more', [b'\t', b'\r', b'\r', b'G', b'\t']),
    ('previous-page', 60, 'list', 'more', [b'\t', b' ', b'b', b'G']),
    ('up-and-down', 60, 'list:full', 'more', [b'\t', b'\x1b[B', b'\x1b[A', b'G']),
    ('last-page', 36, 'list:full', 'more', [b'\t', b'G', b'\t']),
    ('nomore', 36, 'list:full', 'nomore', [b'\t', b'\t']),
    ('exact-height', 21, 'list', 'more', [b'\t', b'\t', b'\r']),
    ('one-row-over', 24, 'list', 'more', [b'\t', b'q']),
    ('menu-after-last-page', 36, 'list', 'more', [b'\t', b'G', b'\x1b[C', b'\x10']),
    ('menu-after-quit-list', 36, 'list', 'more', [b'\t', b'q', b'\x1b[C', b'\x10']),
    ('menu-after-nomore', 36, 'list', 'nomore', [b'\t', b'\x0e', b'\x10']),
]
records = []
for name, count, mode, more, keys in cases:
    row = {'name': name}
    with tempfile.TemporaryDirectory(prefix='rv-wildmode-pager-') as directory:
        fixture = Path(directory)
        for i in range(count):
            (fixture / f'entry-{i:02}').write_bytes(original)
        for side, native in [('native', True), ('rust', False)]:
            menu = ' wildmenu' if name.startswith('menu-') else ''
            result = report.observe(
                (name, original, f':set wildmode={mode} {more}{menu}\r'.encode(), b':edit entry-', False),
                b'', native, following=keys + [b'\x03', b'\x03', b'\x0c'],
                settle_command_escape=False, initial_size=(8, 30), cwd=fixture,
            )
            assert result['saved'] == result['source'] == list(original)
            row[side] = result
    differences = [field for field in ('post', 'acknowledged', 'source', 'saved', 'exit', 'restored')
                   if row['native'][field] != row['rust'][field]]
    differences.extend(f'step-{index}' for index, (native, rust) in enumerate(
        zip(row['native']['following'], row['rust']['following'], strict=True))
        if index < len(keys) and native != rust)
    row['differences'] = differences
    records.append(row)
    output.write_text(json.dumps(records))
    print(name, differences, flush=True)
assert len(records) == len(cases) and not any(row['differences'] for row in records)
print(f'Wildmode paging: {len(records)} Native/Main PTY pairs matched', flush=True)
