#!/usr/bin/env python3
"""Moreのresizeと未出力位置を、元4対と継続22対の全位相で比較する。"""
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

continuations=[('short-j',[(12,80),b'j',b'q',b'\x0c']),('tall-j',[(30,80),b'j',b'q',b'\x0c']),('short-space',[(12,80),b' ',b'q',b'\x0c']),('tall-space',[(30,80),b' ',b'q',b'\x0c']),('short-k',[(12,80),b'k',b'q',b'\x0c']),('short-b',[(12,80),b'b',b'q',b'\x0c']),('tall-k',[(30,80),b'k',b'q',b'\x0c']),('long-wide-j',[(24,120),b'j',b'q',b'\x0c']),('long-narrow-j',[(24,40),b'j',b'q',b'\x0c']),('long-wide-space',[(24,120),b' ',b'q',b'\x0c'])]
extra_fixtures=[]
for name,steps in continuations:
 text=b'abcdef\n'+b''.join((f'L{i:02}'+ ('a'*97 if name.startswith('long') else '')+'\n').encode() for i in range(1,60))
 extra_fixtures.append((name,text,steps))
short=b'abcdef\n'+b''.join(f'L{i:02}\n'.encode() for i in range(1,60))
wide=b'abcdef\n'+(('x'*40+'界'*20+'\n')*60).encode()
long=b'abcdef\n'+b''.join((f'L{i:02}'+'a'*97+'\n').encode() for i in range(1,60))
extra_fixtures +=[('heights',short,[(12,80),(30,80),(24,80),b'j',b'q',b'\x0c']),('widths',long,[(24,40),(24,120),b'j',b'q',b'\x0c']),('wide-odd',wide,[(24,41),b'j',b'q',b'\x0c']),('wide-even',wide,[(24,40),b'j',b'q',b'\x0c']),('partial-line',b'abcdef\n'+b'x'*4000+b'\n',[(24,120),b'j',b'q',b'\x0c']),('newlines',b'abcdef\n'+(b'x'*80+b'\n')*60,[(24,120),b'j',b'q',b'\x0c']),('back-forward',short,[(12,80),b'k',b'j',b'b',b' ',b'q',b'\x0c']),('finish-all',long,[(12,40),b'G',b'\r',b'\x0c']),('wide-back',wide,[(24,41),b'b',b'k',b' ',b'q',b'\x0c'])]

extra_fixtures.append(('same-size-signal',short,[(12,80),b'j',(12,80),b'q',b'\x0c']))
extra_fixtures += [(f'pending-height-{rows}',short,[(24,40),(rows,40),b'q',b'\x0c']) for rows in [12,30]]
for name,text,steps in extra_fixtures:
 r.TEXT=text;row={'label':name}
 for key,native in [('native',True),('rust',False)]:row[key]=r.observe(name,native,(24,80),b':%p\r',steps)
 row['differences']=[key for key in ['snapshots','saved','source','exit','restored'] if row['native'][key]!=row['rust'][key]]
 results.append(row);ROOT.joinpath('target/more-resize-pty.json').write_text(json.dumps(results));print(name,row['differences'],flush=True)
assert len(results)==26
assert not any(row['differences'] for row in results)
print('More resize: 26 Main/Native PTY pairs matched',flush=True)
