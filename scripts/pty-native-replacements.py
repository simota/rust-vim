#!/usr/bin/env python3
"""置換の元byte質問、再描画、Arabic本文を実PTYでNativeと比較する。"""
import hashlib
import importlib.util
import json
import os
from pathlib import Path

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
assert 'Big version without GUI' in report.VERSION and '+arabic' in report.VERSION
output = Path(os.environ.get('RV_NATIVE_REPLACEMENTS_PTY_OBSERVATIONS', 'target/native-replacements-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
paths = [Path(report.VIM).resolve(), Path(report.BINARY), Path(report.SCREEN),
         Path(__file__), Path(report.__file__)]
fingerprints = {str(path): {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
                            'mode': path.stat().st_mode} for path in paths}
cases = [(name, b' y', literal, expected, False) for name, literal, expected in [
    ('ff', b'xFF', bytes.fromhex('c3bf')),
    ('unicode', b'u00ff', bytes.fromhex('c3bf')),
    ('surrogate', b'ud800', bytes.fromhex('eda080')),
    ('above', b'U00110000', bytes.fromhex('f4908080')),
    ('five', b'U00200000', bytes.fromhex('f888808080')),
    ('six', b'U7fffffff', bytes.fromhex('fdbfbfbfbfbf'))]]
for name, suffix in [('tight', 'y'), ('space', ' y'), ('gap8', ' ' * 8 + 'y'),
                     ('ambiguous', 'Ωy'), ('wide', '日y'), ('composing', 'Áy'), ('emoji', '😀y')]:
    cases.append(('legacy-' + name, suffix.encode(), b'U00200000', bytes.fromhex('f888808080'), False))
for name, text in [('lam', 'لا'), ('joining', 'ببب'), ('persian', 'پچژکگی'),
                   ('lam-next', 'بلاب'), ('marks', 'بَتُب'), ('broken', 'ب ب'),
                   ('ligature-marks', 'لاَ'), ('lam-mark-alef', 'لَا'), ('edge', 'بلا')]:
    cases.append(('arabic-' + name, text.encode(), b'U00000041', b'A', True))
cases += [
    ('arabic-leading-fatha', b'', b'u064e', 'َ'.encode(), True),
    ('arabic-leading-fatha-beh', 'ب'.encode(), b'u064e', 'َ'.encode(), True),
    ('arabic-leading-marks', b'', b'u064e\x16u064f', 'َُ'.encode(), True),
]
rows = []
for name, suffix, literal, replacement, arabic in cases:
    original = b'x' + suffix + b'\n'
    command = b':s/x/\x16' + literal + b'/gc\r'
    row = {'name': name, 'command': list(command)}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe((name, original, b'', command, False), b'', native,
            following=[b'y', b'\x0c'] + ([b'$'] if arabic else []),
            ready=lambda screen: any('replace with' in line for line in screen['rows']),
            startup_ready=lambda screen: screen['rows'][0].startswith('x'))
        output.write_text(json.dumps({'fingerprints': fingerprints, 'rows': rows + [row]}))
        value = row[side]
        assert bytes(value['source']) == original, (name, side, 'source')
        assert bytes(value['saved']) == replacement + suffix + b'\n', (name, side, 'saved')
        assert value['exit'] == 0 and value['restored'], (name, side, 'terminal')
    fields = ['during', 'post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored']
    row['differences'] = [field for field in fields if row['native'][field] != row['rust'][field]]
    rows.append(row)
    output.write_text(json.dumps({'fingerprints': fingerprints, 'rows': rows}))
    print(name, row['differences'], flush=True)
assert len(rows) == 25 and not any(row['differences'] for row in rows)
assert all(hashlib.sha256(Path(path).read_bytes()).hexdigest() == value['sha256']
           and Path(path).stat().st_mode == value['mode'] for path, value in fingerprints.items())
print('Native replacements: 25 Main/Native PTY pairs matched')
