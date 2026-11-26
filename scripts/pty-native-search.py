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
# Recorded with the fixed Vim 8.2.3995.
fixed = {tuple(entry['case']): entry['state'] for entry in json.loads(Path(__file__).with_name('native-search-native.json').read_text(encoding='utf-8'))}
rows = []

def verify(name, original, prelude, command, following, expected, cursor=None, **metadata):
    case = (name, original, prelude, command, False)
    row = {'name': name, 'original': list(original), 'command': list(command), **metadata}
    ready = None if cursor is None else lambda screen: screen['cursor'] == cursor
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe(case, b'', native, ready=ready, following=following)
        output.write_text(json.dumps({'fingerprints': fingerprints, 'rows': rows + [row]}))
    row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source',
                                         'saved', 'exit', 'restored']
                          if row['native'][key] != row['rust'][key]]
    for side in ['native', 'rust']:
        assert bytes(row[side]['saved']) == expected
        assert bytes(row[side]['source']) == original
        assert row[side]['exit'] == 0 and row[side]['restored']
    rows.append(row)
    output.write_text(json.dumps({'fingerprints': fingerprints, 'rows': rows}))
    print(metadata.get('pending'), name, row['differences'], flush=True)
    expected_state = fixed.pop((name, metadata.get('pending')))
    for editor, state in zip(('native', 'rust'), (row['native'], row['rust']), strict=True):
        snapshot = {field: state[field] for field in ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')}
        assert snapshot == expected_state, ('fixed native-search', (name, metadata.get('pending')), editor, expected_state, snapshot)

for pending in [False, True]:
    for name, literal, pattern in domains:
        if pending and name in ['unicode', 'surrogate']:
            continue
        original = b'start\nlast\n' if pending else b'start\n' + pattern + b'\nlast\n'
        prelude = b'' if pending else b':edit! ++enc=utf-8 ++bad=keep\rgg0'
        command = b'/\x16' + literal + (b'' if pending else b'\r')
        cursor = [2 if name == 'above' else 1, 23] if pending else [0, 1]
        following = [b'X', b'\x03'] if pending else [b'iX\x1b\x1b[0;0R', b'\x0c']
        expected = original if pending else b'start\nX' + pattern + b'\nlast\n'
        verify(name, original, prelude, command, following, expected, cursor,
               pending=pending, literal=list(literal))

_, literal, pattern = domains[3]
setup = b':edit! ++enc=utf-8 ++bad=keep\rgg0'
quoted = b'\x16' + literal
for name, target, prelude, command, following in [
    ('staged-repeat', pattern, setup, b'/', [b'\x16', literal, b'\r', b'j', b'N']),
    ('prefix', b'Prefix' + pattern, setup, b'/Prefix', [quoted, b'\r', b'j']),
    ('offset', pattern, setup, b'/', [quoted, b'/e', b'\r', b'j']),
    ('suffix', pattern + b'Q', setup, b'/', [quoted, b'Q', b'\r', b'j']),
    ('backward', pattern, setup + b'G', b'?' + quoted, [b'\r', b'j']),
]:
    original = b'start\n' + target + b'\nlast\n' + target + b'\n'
    verify(name, original, prelude, command, following, original)

assert len(rows) == 13 and not any(row['differences'] for row in rows)
assert all(hashlib.sha256(Path(path).read_bytes()).hexdigest() == value['sha256']
           and Path(path).stat().st_mode == value['mode'] for path, value in fingerprints.items())
print(f'Native numeric search: {len(rows)} Main/Native PTY pairs matched')
assert not fixed, ('unused fixed terminal observations', list(fixed))
