#!/usr/bin/env python3
"""filename診断によるmacro/global停止をNativeの全状態・履歴へ比較する。"""
import json,os,subprocess,tempfile
from pathlib import Path
from differential import vim_state
from mapping_reference import native_state
os.environ['SHELL']='/bin/sh'
marks='abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.'+chr(39)+chr(96)+chr(34)+'<>'
rows=[];output=Path('/tmp/rust-vim-filename-diagnostic-input.json')
for command in [r'!true %:s/\(/X/',r'%!cat %:s/\(/X/']:
 with tempfile.TemporaryDirectory(prefix='rust-vim-filename-diagnostic-macro-') as d:
  root=Path(d);registers=[['a',':'+command+'\riZ\x1b','v']];keys='@a\r'
  native=vim_state('body',keys,root,initial_registers=registers,observed_registers='.:/%#',observed_marks=marks)
  (root/'program').write_text(json.dumps({'commands':[],'keys':keys,'registers':registers,'physical_keys':True,'key_delay_ms':10,'setup_as_keys':True}))
  rust=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(root/'vim-input'),str(root/'program'),'--commands'],text=True,timeout=10));rows.append({'kind':'macro','command':command,'native':native,'rust':rust});output.write_text(json.dumps(rows,ensure_ascii=False,indent=2));assert native==rust,rows[-1]
for filter_ in [False,True]:
 with tempfile.TemporaryDirectory(prefix='rust-vim-filename-diagnostic-global-') as d:
  root=Path(d);counter=root/'calls';child=root/'child.py';child.write_text('from pathlib import Path\nimport sys\np=Path('+repr(str(counter))+')\np.write_bytes((p.read_bytes() if p.exists() else b"")+b"X")\n'+('sys.stdout.buffer.write(sys.stdin.buffer.read().upper())\n' if filter_ else ''))
  command='g/^/'+('.!' if filter_ else '!')+'/usr/bin/python3 '+str(child)+r' %:s/\(/X/';keys=':'+command+'\r'+'\r'*5
  native=native_state('a\nb\nc','',keys,root,time_steps={0:1000});tree=native.pop('history');history={k:tree[k] for k in ['seq_cur','seq_last','save_cur','save_last','time_cur']};native_calls=len(counter.read_bytes());counter.unlink()
  (root/'program').write_text(json.dumps({'commands':[],'keys':keys+'\x1b','physical_keys':True,'setup_as_keys':True,'key_delay_ms':10,'time_steps':{'0':1000}}))
  rust=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(root/'vim-input'),str(root/'program'),'--commands'],text=True,timeout=10));rust_history=rust.pop('history');rust_calls=len(counter.read_bytes());row={'kind':'global','filter':filter_,'native':native,'rust':rust,'native_history':history,'rust_history':rust_history,'native_calls':native_calls,'rust_calls':rust_calls};rows.append(row);output.write_text(json.dumps(rows,ensure_ascii=False,indent=2));assert native==rust and history==rust_history and native_calls==rust_calls==1,row
assert len(rows)==4
print('Filename diagnostics: macro/global complete states, histories and single child execution matched',len(rows))
