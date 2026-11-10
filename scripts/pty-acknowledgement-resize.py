#!/usr/bin/env python3
"""表示済みのEnter待ちをサイズ変更し、物理セル・cursor・復帰を比較する。"""
from pathlib import Path
import importlib.util
import json

path = Path(__file__).with_name('pty-command-line-wrap-resize.py')
spec = importlib.util.spec_from_file_location('resize_observer', path)
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)
ROOT = r.ROOT
r.ROOT = ROOT / 'target/acknowledgement-resize-observer'
(r.ROOT / 'target').mkdir(parents=True, exist_ok=True)
fixtures = [
    (name + '-' + ending.decode(), ending, [size, b'\r', b'\x0c'])
    for ending in [b'report?', b'zzz']
    for name, size in [('wider', (24, 120)), ('narrower', (24, 40)), ('height', (12, 80))]
]
fixtures += [
    ('long-narrow', b'x' * 90, [(24, 40), b'\r', b'\x0c']),
    ('long-wide', b'x' * 90, [(24, 120), b'\r', b'\x0c']),
    ('height-cycle', b'report?', [(12, 80), (30, 80), b'\r', b'\x0c']),
    ('height-grow', b'report?', [(30, 80), b'\r', b'\x0c']),
    ('wide-odd', ('界' * 40).encode(), [(24, 41), (24, 80), b'\r', b'\x0c']),
    ('wide-even', ('界' * 40).encode(), [(24, 40), (24, 80), b'\r', b'\x0c']),
    ('combining', ('e\u0301' * 90).encode(), [(24, 20), (24, 80), b'\r', b'\x0c']),
]
results = []
for label, ending, steps in fixtures:
    result = {'label': label}
    for key, native in [('native', True), ('rust', False)]:
        result[key] = r.observe(label, native, (24, 80), b':set ' + b' ' * 170 + ending + b'\r', steps)
    result['differences'] = [key for key in ['snapshots', 'saved', 'source', 'exit', 'restored']
                             if result['native'][key] != result['rust'][key]]
    results.append(result)
    (ROOT / 'target/acknowledgement-resize-pty.json').write_text(json.dumps({'observations': results}))
    print(label, result['differences'], flush=True)
assert len(results) == 13
assert not any(row['differences'] for row in results)
print('Acknowledgement resize: 13 Main/Native full-screen, saved-byte and terminal-restoration pairs matched', flush=True)
