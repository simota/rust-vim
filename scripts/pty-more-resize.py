#!/usr/bin/env python3
"""Moreのresizeの未解決回帰。通常printの対照を含めて全位相を比較する。"""
from pathlib import Path
import importlib.util,json
p=Path(__file__).with_name('pty-command-line-wrap-resize.py');spec=importlib.util.spec_from_file_location('resize',p);r=importlib.util.module_from_spec(spec);spec.loader.exec_module(r)
ROOT=r.ROOT;r.ROOT=r.ROOT/'target/more-resize-observer';(r.ROOT/'target').mkdir(parents=True,exist_ok=True)
r.TEXT=b'abcdef\n'+b''.join(f'L{i:02}\n'.encode() for i in range(1,40))
results=[]
for name,steps in [('control',[b'q',b'\x0c']),('wider',[(24,120),b'q',b'\x0c']),('shorter',[(12,80),b'q',b'\x0c']),('taller',[(30,80),b'q',b'\x0c'])]:
 row={'label':name}
 for key,native in [('native',True),('rust',False)]:row[key]=r.observe(name,native,(24,80),b':%p\r',steps)
 row['differences']=[k for k in ['snapshots','saved','source','exit','restored'] if row['native'][k]!=row['rust'][k]]
 results.append(row);ROOT.joinpath('target/more-resize-pty.json').write_text(json.dumps(results));print(name,row['differences'],flush=True)
assert len(results)==4
assert not any(row['differences'] for row in results)
