#!/usr/bin/env python3
"""同じfileのedit報告が消える未実装条件。通常の対照と負contextからの復帰を保持する。"""
# TODO(agent): UNVERIFIED 通常:edit! %のfile報告をNativeと同じ本文cursorで表示する。
from pathlib import Path
import importlib.util
import json

path = Path(__file__).with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report_observer', path)
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)
ROOT = r.ROOT
r.ROOT = ROOT / 'target/edit-file-report-observer'
(r.ROOT / 'target').mkdir(parents=True, exist_ok=True)
r.OTHER = b'unused\n'
TEXT = b'abcdef\n \tsecond\nthird\nfourth\nlast\n'
def settle(screen):
    return b'\r' if 'Press ENTER' in screen['rows'][-1] else b''
results = []
for label, command, steps in [
    ('control', b':edit! %\r', [b':print\r', settle]),
    ('after-negative', b':-3;.+5\r', [b':edit! %\r', b':print\r', settle]),
]:
    row = {'label': label}
    for key, native in [('native', True), ('rust', False)]:
        row[key] = r.observe((label, TEXT, b':set noro\r', command, False), b'', native,
                             following=[settle] + steps + [b'\x0c', b':1\r'])
        assert bytes(row[key]['saved']) == TEXT and bytes(row[key]['source']) == TEXT
    row['differences'] = [k for k in ['post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored']
                          if row['native'][k] != row['rust'][k]]
    results.append(row)
    (ROOT / 'target/edit-file-report-pty.json').write_text(json.dumps(results))
    print(label, row['differences'], flush=True)
assert len(results) == 2
assert not any(row['differences'] for row in results)
