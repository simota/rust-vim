#!/usr/bin/env python3
"""Visualの本文・カーソル・全レジスタ・名前/特殊マークを比較する予備コーパス。"""
from pathlib import Path
import sys,json
sys.dont_write_bytecode=True
from differential import compare
cases=[]
for initial in ['abc def\n  second\nlast', '日本語\n  カタカナ\nlast', 'abc', '', '\t ab\n\nlast']:
    for prefix in ['', 'l']:
        for mode in ['v','V']:
            for motion in ['', 'l', 'h', 'j', 'w', '$']:
                for op in ['d','c','y']:
                    for suffix in ['', '.']:
                        cases.append((initial,prefix+mode+motion+op+('X\x1b' if op=='c' else '')+suffix+'\x1b'))
failures=[]
for i,(initial,keys) in enumerate(cases):
    try:
        compare(initial,keys,observed_registers='.:/',observed_marks='<>[]')
    except Exception as e:
        failures.append(dict(initial=initial,keys=keys,error=str(e)))
        print(i,repr(keys),str(e),flush=True)
Path('/tmp/rust-vim-visual-matrix-failures.json').write_text(json.dumps(failures,ensure_ascii=False))
print(len(cases)-len(failures),'/',len(cases),'full states matched',flush=True)
assert not failures
