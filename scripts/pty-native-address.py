#!/usr/bin/env python3
"""数値引用した検索番地の移動・失敗画面・ACK・保存をNative/Mainで照合する。"""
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
output = Path(os.environ.get('RV_NATIVE_ADDRESS_PTY_OBSERVATIONS', 'target/native-address-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
paths = [Path(report.VIM).resolve(), Path(report.BINARY), Path(report.SCREEN),
         Path(__file__), Path(report.__file__)]
fingerprints = {str(path): {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
                            'mode': path.stat().st_mode} for path in paths}
rows = []
for name, literal, missing, pattern in [
        ('surrogate', b'ud800', b'ud801', b'\xed\xa0\x80'),
        ('above-unicode', b'U00110000', b'U00110001', b'\xf4\x90\x80\x80'),
        ('six-byte', b'U7fffffff', b'U7ffffffe', b'\xfd\xbf\xbf\xbf\xbf\xbf')]:
    for fails in [False, True]:
        for delimiter in [b'/', b'?']:
            original = b'start\n' + pattern + b'\nlast\n'
            command = b':' + delimiter + b'\x16' + (missing if fails else literal) + delimiter + b'\r'
            case = (name, original, b':edit! ++enc=utf-8 ++bad=keep\rgg0', command, False)
            following = [b'\x0c'] if fails else [b'iX\x1b\x1b[0;0R', b'\x0c']
            row = {'name': name, 'fails': fails, 'command': list(command)}
            for side, native in [('native', True), ('rust', False)]:
                row[side] = report.observe(case, b'', native, following=following,
                    ready=lambda screen: (any('E486: Pattern not found:' in line for line in screen['rows'])
                                          if fails else screen['cursor'] == [0, 1]))
                output.write_text(json.dumps({'fingerprints': fingerprints, 'rows': rows + [row]}))
            row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source',
                                                 'saved', 'exit', 'restored']
                                  if row['native'][key] != row['rust'][key]]
            expected = original if fails else b'start\nX' + pattern + b'\nlast\n'
            for side in ['native', 'rust']:
                assert bytes(row[side]['source']) == original
                assert bytes(row[side]['saved']) == expected
                assert row[side]['exit'] == 0 and row[side]['restored']
            rows.append(row)
            output.write_text(json.dumps({'fingerprints': fingerprints, 'rows': rows}))
            print(name, fails, delimiter, row['differences'], flush=True)
assert len(rows) == 12 and not any(row['differences'] for row in rows)
assert all(hashlib.sha256(Path(path).read_bytes()).hexdigest() == value['sha256']
           and Path(path).stat().st_mode == value['mode'] for path, value in fingerprints.items())
print('Native search addresses: 12 Main/Native PTY pairs matched')
