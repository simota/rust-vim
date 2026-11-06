#!/usr/bin/env python3
"""ローカルマーク操作の予備全状態比較。"""
import json
from pathlib import Path
import sys
sys.dont_write_bytecode=True
from differential import compare
cases=[]
for initial in ['abc def\n  second\nlast','日本語\n a éz\nlast','\t abc\n\nlong last','']:
    for prefix in ['', 'l', '$', 'j$']:
        for motion in ['`a', "'a"]:
            for operation in ['', 'd', 'y', 'c']:
                base=prefix+'maG0'+operation+motion+('Q\x1b' if operation=='c' else '')
                for suffix in ['', 'u', '.'] if operation in ['d','c'] else ['']:
                    cases.append((initial,base+suffix+'\x1b'))
for name in 'abcdefghijklmnopqrstuvwxyz':
    cases.append(('abc def\n  next', 'llm'+name+'j0`'+name))
failures=[]
for index,(initial,keys) in enumerate(cases):
    try:
        compare(initial,keys,observed_registers='.:/')
    except Exception as error:
        failures.append({'initial':initial,'keys':keys,'error':str(error)})
        print(index,repr(keys),str(error),flush=True)
Path('/tmp/rust-vim-mark-command-failures.json').write_text(json.dumps(failures,ensure_ascii=False))
print(f'{len(cases)-len(failures)}/{len(cases)} full states matched',flush=True)
assert not failures
