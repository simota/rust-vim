#!/usr/bin/env python3
import json,os,subprocess,sys,tempfile
from pathlib import Path
sys.path.insert(0,'scripts')
from mapping_reference import native_state
os.environ['SHELL']='/bin/sh';rows=[]
for command,tail in [(c,t) for c in ['1r !cat','2,3!cat','2,3w !cat'] for t in ['', 'u', 'u\x12']]:
 with tempfile.TemporaryDirectory(prefix='rust-vim-pipe-missing-') as d:
  root=Path(d);setup='set shell=/nonexistent/rust-vim-shell nostmp';keys=':'+command+'\r';n=native_state('aaa\nbbb\nccc\nddd',setup,keys+'\r'+tail,root,time_steps={0:1000},filter_barriers={len(keys+'\r'):1});tree=n.pop('history');(root/'p').write_text(json.dumps({'commands':[setup],'keys':keys+tail,'physical_keys':True,'setup_as_keys':True,'key_delay_ms':10,'time_steps':{'0':1000}}));p=subprocess.run(['target/debug/examples/ex-driver',str(root/'vim-input'),str(root/'p'),'--commands'],capture_output=True,text=True,timeout=10);assert p.returncode==0,p.stderr;r=json.loads(p.stdout);h=r.pop('history');rows.append({'command':command,'tail':tail,'native':n,'rust':r,'native_history':tree,'rust_history':h});Path('/tmp/rust-vim-shell-pipe-exec.json').write_text(json.dumps(rows,indent=2));print(command,n['text'],r['text'],n['cursor'],r['cursor'],n==r,flush=True)

fields=['seq_cur','seq_last','save_cur','save_last','time_cur']
for row in rows:
 assert row['native']==row['rust'],row['command']
 assert {k:row['native_history'][k] for k in fields}==row['rust_history'],row['command']
print('Shell exec failures complete states/history matched',len(rows))
