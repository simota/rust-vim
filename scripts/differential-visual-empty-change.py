#!/usr/bin/env python3
"""空のVisual変更と通常変更を、元M2と同じ全状態でNativeへ比較する。"""
import json
import shutil
import subprocess
from differential import compare

MARKS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]<>.^"\'`'
ORIGINAL = json.loads(r'''{"initial":"pre \"one two\" tail\nx (a(b)c) y\nend","keys":"\u001br日\u001b\u001bqaddq@a\u001b\u001b2viw\"ad\u001b\u001b2v3ki\"c\u001biQ\rZ\u001b\u001b\u001b\u001b","initial_registers":[["b","日x\nq","\u00163"]],"family":8}''')

if __name__ == '__main__':
    assert subprocess.check_output([shutil.which('vim'), '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
    layouts = [('named-delete', 'end', '"adiw'), ('small-delete', 'x', 'x'),
               ('existing-empty-line', '\n', 'G'), ('empty-buffer', '', '')]
    operations = [('change', 'vcQ\x1b'), ('named-change', 'v"ccQ\x1b'),
                  ('append-change', 'v"AcQ\x1b'), ('blackhole', 'v"_cQ\x1b'),
                  ('delete', 'vd'), ('yank', 'vy'), ('normal-change', 'c$Q\x1b')]
    fixtures = [(label + '/' + op, initial, prefix + keys)
                for label, initial, prefix in layouts for op, keys in operations]
    fixtures += [('nonempty/' + label, 'end', keys) for label, keys in operations[:2] + operations[3:4]]
    assert len(fixtures) == 31
    for label, initial, keys in fixtures:
        compare(initial, keys, initial_registers=[['a', 'OLD', 'v'], ['c', 'KEEP', 'v']],
                observed_registers='.:/', observed_marks=MARKS)
        print('visual empty change', label, 'matched', flush=True)
    compare(ORIGINAL['initial'], ORIGINAL['keys'], initial_registers=ORIGINAL['initial_registers'],
            observed_registers='.:/', observed_marks=MARKS)
    print('Visual empty change: 31 controls and original generated case9898 full states matched', flush=True)
