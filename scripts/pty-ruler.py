#!/usr/bin/env python3
"""Compare Vim's default ruler in the footer and the status line."""
import importlib.util
import json
import os
from pathlib import Path

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_RULER_OBSERVATIONS', 'target/ruler-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)

body = b'abcdef\nnext\nlast\n'
tabs = b'\ta\n\n'
wide = '界abc\nnext\n'.encode()
long = b''.join(f'{number:04}\n'.encode() for number in range(1, 101))
wrapped = b'x' * 1000 + b'\nnext\n'
redraw = [b'\x1b\x0c']
fixtures = [
    ('footer', 80, body, b':set ru\r', b'll', [b':', *redraw]),
    ('statusline', 80, body, b':set ru ls=2\r', b'll', [b':', *redraw]),
    ('narrow-footer', 14, body, b':set ru\r', b'jjl', []),
    ('narrow-wide', 12, wide, b':set ru\r', b'l', []),
    ('wide-with-numbers', 80, wide, b':set ru nu\r', b'l', []),
    ('tab', 80, tabs, b':set ru\r', b'0', []),
    ('tab-insert', 80, tabs, b':set ru\r', b'i', redraw),
    ('tab-statusline-command', 80, tabs, b':set ru ls=2\r', b'0', [b':', *redraw]),
    ('blank-line', 80, tabs, b':set ru\r', b'j', []),
    ('empty', 80, b'', b':set ru\r', b'', []),
    ('empty-insert', 80, b'', b':set ru\r', b'i', redraw),
    ('top', 80, long, b':set ru\r', b'', []),
    ('middle', 80, long, b':set ru\r', b'50Gzz', []),
    ('bottom', 80, long, b':set ru\r', b'G', []),
    ('overflow', 20, wrapped, b':set ru\r', b'', []),
    ('print', 80, body, b':set ru\r', b':2p\r', []),
    ('wrapped-command', 20, body, b':set ru\r', b':' + b'x' * 58, redraw),
    ('narrow-insert', 18, body, b':set ru\r', b'i', redraw),
    ('narrow-visual', 18, body, b':set ru\r', b'Vj', redraw),
    ('reset', 80, body, b':set ru\r', b':set ru&\r', []),
    ('resize-statusline', 80, body, b':set ru ls=2\r', b'll', [(24, 60), (24, 80)]),
]
for name, columns, length, setup in [
    ('print-before-ruler', 80, 61, b':set ru\r'),
    ('print-at-ruler', 80, 62, b':set ru\r'),
    ('print-over-ruler', 80, 79, b':set ru\r'),
    ('narrow-print-over-ruler', 20, 14, b':set ru\r'),
    ('print-with-statusline-ruler', 80, 65, b':set ru ls=2\r'),
]:
    original = b'abcdef\n' + b'X' * length + b'\nlast\n'
    fixtures.append((name, columns, original, setup, b':2p\r', [b'\x0c']))
for name, columns, length, settings in [
    ('query-before-ruler', 80, 48, b'ru'),
    ('query-at-ruler', 80, 49, b'ru'),
    ('query-over-ruler', 24, 4, b'ru'),
    ('query-with-statusline-ruler', 80, 55, b'ru ls=2'),
]:
    setup = b':set ' + settings + b' wildignore=' + b'x' * length + b'\r'
    fixtures.append((name, columns, body, setup, b':set wildignore?\r', [b'\x0c']))
observations = []
for name, columns, original, setup, keys, following in fixtures:
    ready = None
    if not original:
        ready = lambda screen: screen['rows'][1] == '~'
    elif original in (tabs, wrapped):
        ready = lambda screen: bool(screen['rows'][0])
    case = (name, original, setup, keys, False)
    native, rust = [
        report.observe(case, b'', side, following=following, initial_size=(24, columns),
                       startup_ready=ready)
        for side in (True, False)
    ]
    for side in (native, rust):
        assert bytes(side['saved']) == bytes(side['source']) == original
    fields = ('post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
    differences = [key for key in fields if native[key] != rust[key]]
    observations.append({'name': name, 'differences': differences, 'native': native, 'rust': rust})
    output.write_text(json.dumps(observations, ensure_ascii=False))
    print(name, differences, flush=True)
assert len(observations) == len(fixtures) and not any(row['differences'] for row in observations)
