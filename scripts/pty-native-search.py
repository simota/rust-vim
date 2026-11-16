#!/usr/bin/env python3
"""数値引用検索のNative文字値、残留prompt、入力cursor、保存を実TTYで比較する。"""
import hashlib
import importlib.util
import json
import os
from pathlib import Path

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
assert 'Big version without GUI' in report.VERSION
output = Path(os.environ.get('RV_NATIVE_SEARCH_PTY_OBSERVATIONS', 'target/native-search-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
paths = [Path(report.VIM).resolve(), Path(report.BINARY), Path(report.SCREEN),
         Path(__file__), Path(report.__file__)]
fingerprints = {str(path): {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
                            'mode': path.stat().st_mode} for path in paths}
domains = [('unicode', b'u00ff', b'\xc3\xbf'),
           ('surrogate', b'ud800', b'\xed\xa0\x80'),
           ('above', b'U00110000', b'\xf4\x90\x80\x80'),
           ('five', b'U00200000', b'\xf8\x88\x80\x80\x80'),
           ('six', b'U7fffffff', b'\xfd\xbf\xbf\xbf\xbf\xbf')]
rows = []
for pending in [False, True]:
    for name, literal, pattern in domains:
        if pending and name in ['unicode', 'surrogate']:
            continue
        original = b'start\nlast\n' if pending else b'start\n' + pattern + b'\nlast\n'
        prelude = b'' if pending else b':edit! ++enc=utf-8 ++bad=keep\rgg0'
        command = b'/\x16' + literal + (b'' if pending else b'\r')
        cursor = [2 if name == 'above' else 1, 23] if pending else [0, 1]
        following = [b'X', b'\x03'] if pending else [b'iX\x1b\x1b[0;0R', b'\x0c']
        case = (name, original, prelude, command, False)
        row = {'name': name, 'pending': pending, 'literal': list(literal),
               'original': list(original), 'command': list(command)}
        for side, native in [('native', True), ('rust', False)]:
            row[side] = report.observe(case, b'', native,
                                       ready=lambda screen: screen['cursor'] == cursor,
                                       following=following)
            output.write_text(json.dumps({'fingerprints': fingerprints, 'rows': rows + [row]}))
        row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source',
                                             'saved', 'exit', 'restored']
                              if row['native'][key] != row['rust'][key]]
        expected = original if pending else b'start\nX' + pattern + b'\nlast\n'
        for side in ['native', 'rust']:
            assert bytes(row[side]['saved']) == expected
            assert bytes(row[side]['source']) == original
            assert row[side]['exit'] == 0 and row[side]['restored']
        rows.append(row)
        output.write_text(json.dumps({'fingerprints': fingerprints, 'rows': rows}))
        print(pending, name, row['differences'], flush=True)
assert len(rows) == 8 and not any(row['differences'] for row in rows)
assert all(hashlib.sha256(Path(path).read_bytes()).hexdigest() == value['sha256']
           and Path(path).stat().st_mode == value['mode'] for path, value in fingerprints.items())
print('Native numeric search: 8 Main/Native PTY pairs matched')
