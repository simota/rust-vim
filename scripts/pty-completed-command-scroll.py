#!/usr/bin/env python3
"""本文scroll時の完了済みEx入力の消去と、非scroll時の保持を比較する。"""
from pathlib import Path
import importlib.util
import json

path = Path(__file__).with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report_observer', path)
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)
ROOT = r.ROOT
r.ROOT = ROOT / 'target/completed-command-scroll-observer'
(r.ROOT / 'target').mkdir(parents=True, exist_ok=True)
r.OTHER = b'unused\n'

def settle(screen):
    return b'q' if '-- More --' in screen['rows'][-1] else b'\r' if 'Press ENTER' in screen['rows'][-1] else b''

lines = b''.join(f'line{i:02}\n'.encode() for i in range(1, 61))
fixtures = [(f'j-{length}', b'abcdef\n' + b'x' * length + b'\n', b'j')
            for length in [1600, 1760, 1840, 1841, 4000]]
fixtures += [('far-normal', lines, b'50G'),
             ('leave-long-first-line', b'x' * 4000 + b'\nlast\n', b'j')]
results = []
for label, original, command in fixtures:
    row = {'label': label}
    for key, native in [('native', True), ('rust', False)]:
        # 長い先頭行は全体が表示されないため、最初の物理行で起動を確認する。
        ready = (lambda sc: sc['rows'][0] == 'x' * 80) if original.startswith(b'x' * 4000) else None
        row[key] = r.observe((label, original, b':set noro\r', command, False), b'', native,
                             following=[settle, b'\x0c'], startup_ready=ready)
        assert bytes(row[key]['saved']) == original and bytes(row[key]['source']) == original
    row['differences'] = [k for k in ['post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored']
                          if row['native'][k] != row['rust'][k]]
    results.append(row)
    (ROOT / 'target/completed-command-scroll-pty.json').write_text(json.dumps(results))
    print(label, row['differences'], flush=True)
assert len(results) == 7
assert not any(row['differences'] for row in results)
print('Completed command scroll: 7 Main/Native full-screen and independent saved-byte pairs matched', flush=True)
