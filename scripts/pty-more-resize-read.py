#!/usr/bin/env python3
"""More resize後のglobal read/printの画面と編集本文を比較する。"""
from pathlib import Path
import importlib.util,json
p=Path(__file__).with_name('pty-global-read-report.py');s=importlib.util.spec_from_file_location('r',p);r=importlib.util.module_from_spec(s);s.loader.exec_module(r)
r.OTHER=b'added\n'
results=[]
original=b''.join(f'a{i:02}\n'.encode() for i in range(40))
for ro, label, resize, response in [(False,'wider',(24,120),b'q'),(False,'shorter',(12,80),b'q'),(False,'taller',(30,80),b'q'),(False,'short-j',(12,80),b'j'),(False,'short-space',(12,80),b' '),(False,'tall-space',(30,80),b' '),(True,'ro-shorter',(12,80),b'q'),(True,'ro-short-space',(12,80),b' '),(False,'narrow-j',(24,40),b'j'),(True,'ro-narrow-j',(24,40),b'j'),(False,'wide-space',(24,120),b' '),(True,'ro-short-j',(12,80),b'j'),(False,'repeat-height-j',(12,80),b'j'),(False,'repeat-width-j',(24,40),b'j'),(False,'resize-after-j',(12,80),b'j')]:
 case=(label,original,b':set '+(b'ro' if ro else b'noro')+b' report=2\r',b':g/^a/read <other>|p\r',ro)
 def ack(screen):return b'\r' if 'Press ENTER' in screen['rows'][-1] else b'q' if '-- More --' in screen['rows'][-1] else b''
 steps=[resize]+ ([(30,80)] if label=='repeat-height-j' else [(24,120)] if label=='repeat-width-j' else [])+[response,ack,b'\x0c']
 if label=='resize-after-j':steps=[resize,response,(24,80),b'q',b'\x0c']
 completed=min(40,23-int(ro)+(resize[0]-1 if response==b' ' else 1 if response==b'j' else 0))
 row={'label':label}
 for k,n in [('native',True),('rust',False)]:row[k]=r.observe(case,b'',n,following=steps,ready=lambda screen:'-- More --' in screen['rows'][-1],following_ready={b' ':lambda screen:'Press ENTER' in screen['rows'][-1]} if response==b' ' and completed==40 else None)
 row['differences']=[k for k in ['saved','source','exit','restored','during','post','acknowledged','following'] if row['native'][k]!=row['rust'][k]]
 expected=b''.join(f'a{i:02}\n'.encode()+(b'added\n' if i<completed else b'') for i in range(40))
 for key in ['native','rust']:
  assert bytes(row[key]['saved'])==expected and bytes(row[key]['source'])==original
 results.append(row);r.ROOT.joinpath('target/more-resize-read-pty.json').write_text(json.dumps(results));print(label,row['differences'],flush=True)
assert len(results)==15
assert not any(row['differences'] for row in results)
