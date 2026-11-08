#!/usr/bin/env python3
"""シェルread/writeをNativeの全状態・undo・元file・子入力へ比較する。"""
import json,os,subprocess,sys,tempfile
from pathlib import Path
from mapping_reference import native_state
os.environ['SHELL']='/bin/sh'
initial='  aaa\nbbb\nccc\nddd';prefix='majmbjmcjmd"zyygg';rows=[];failures=[]
output=Path('/tmp/rust-vim-shell-io.json')
variants=[('read','r',b'  X\nY\n',0),('read','0r',b'X\n',0),('read','$r',b'X',0),('read','2r',b'',0),('read','r',b'\n',0),('read','r',b'ERR\n',7),('read-force','r!',b'X\n',0),('read','1,2r',b'X\n',0),('write','w',b'',0),('write','2,3w',b'',0),('write','w',b'',7)]
scenarios=[(initial,prefix,variants),('', '', [('read','r',b'X\nY\n',0),('read','0r',b'X\n',0),('read','r',b'',0),('read','r',b'\n',0),('write','w',b'',0)]),('solo','', [('read','r',b'  X\nY',0),('read','0r',b'X\n',0),('read','r',b'',0),('write','w',b'',0)])]
for initial,prefix,variants in scenarios:
 for mode,command,data,status in variants:
  for tail in ['', 'u','u\x12']:
   with tempfile.TemporaryDirectory(prefix='rust-vim-shell-read-write-native-') as d:
    root=Path(d);child=root/'child.py';state=root/'child.json'
    child.write_text('import json,os,stat,sys\nfrom pathlib import Path\nmode='+repr(mode)+'\nsource=sys.stdin.buffer.read() if mode=="write" else b""\nPath('+repr(str(state))+').write_text(json.dumps({"input":list(source),"tty":[os.isatty(i) for i in range(3)],"regular":[stat.S_ISREG(os.fstat(i).st_mode) for i in range(3)]}))\nsys.stdout.buffer.write('+repr(data if mode!='write' else b'child\n')+')\nraise SystemExit('+str(status)+')\n')
    command_line=command+(' ' if mode=='read-force' else ' !')+'/usr/bin/python3 '+str(child)
    acknowledge='\r' if mode=='write' or status else ''
    keys=prefix+':'+command_line+'\r'+acknowledge+tail
    row={'initial':initial,'mode':mode,'command':command_line,'output':list(data),'status':status,'tail':tail,'keys':keys};rows.append(row)
    try:
     value=native_state(initial,'set shell=/bin/sh',keys,root,time_steps={0:1000},observed_options=['shelltemp','shellredir'],filter_barriers={len(prefix+':'+command_line+'\r'+acknowledge):1})
     native_child=json.loads(state.read_text());native_file=list((root/'vim-input').read_bytes());tree=value.pop('history');history={k:tree[k] for k in ['seq_cur','seq_last','save_cur','save_last','time_cur']};value.pop('options')
     program={'commands':['set shell=/bin/sh'],'keys':prefix+':'+command_line+'\r'+tail+'\x1b','physical_keys':True,'setup_as_keys':True,'key_delay_ms':10,'time_steps':{'0':1000}};(root/'program.json').write_text(json.dumps(program))
     state.unlink()
     result=subprocess.run(['target/debug/examples/ex-driver',str(root/'vim-input'),str(root/'program.json'),'--commands'],capture_output=True,text=True,timeout=10)
     assert result.returncode==0,(command_line,tail,result.stderr)
     rust=json.loads(result.stdout.splitlines()[-1]);rust_history=rust.pop('history');rust_child=json.loads(state.read_text());rust_file=list((root/'vim-input').read_bytes())
     row.update(native=value,rust=rust,native_history=history,rust_history=rust_history,native_undo_tree=tree,native_child=native_child,rust_child=rust_child,native_file=native_file,rust_file=rust_file,observer=json.loads((root/'observer-exit.json').read_text()))
     row['matched']=value==rust and history==rust_history and native_file==rust_file==list((initial+('\n' if initial else '')).encode()) and native_child['input']==rust_child['input']
     if not row['matched']:failures.append(row)
     print(mode,command,repr(data),status,repr(tail),'matched',row['matched'],flush=True)
    except Exception as e:row['error']=str(e);raise
    finally:output.write_text(json.dumps({'observations':rows,'failures':failures},ensure_ascii=False,indent=2))
initial='  aaa\nbbb\nccc\nddd';prefix='majmbjmcjmd"zyygg'
seed=r"r !printf '  X\n'"
for before,command,calls,answers in [(seed,'r!!',2,0),(seed,'r! !',2,0),(seed,'w !!',2,1),('',r"g/[ac]/r !printf 'X\n'",2,0),('','g/[ac]/.w !true',2,1)]:
 for tail in ['', 'u','u\x12']:
  with tempfile.TemporaryDirectory(prefix='rust-vim-shell-io-history-') as d:
   root=Path(d);head=prefix+(':'+before+'\r' if before else '');ex=head+':'+command+'\r';keys=ex+'\r'*answers+tail
   native=native_state(initial,'set shell=/bin/sh',keys,root,time_steps={0:1000},filter_barriers={len(ex+'\r'*answers):calls});tree=native.pop('history');history={k:tree[k] for k in ['seq_cur','seq_last','save_cur','save_last','time_cur']};native_file=list((root/'vim-input').read_bytes())
   (root/'program.json').write_text(json.dumps({'commands':['set shell=/bin/sh'],'keys':ex+tail+'\x1b','physical_keys':True,'setup_as_keys':True,'key_delay_ms':10,'time_steps':{'0':1000}}))
   result=subprocess.run(['target/debug/examples/ex-driver',str(root/'vim-input'),str(root/'program.json'),'--commands'],capture_output=True,text=True,timeout=10);assert result.returncode==0,result.stderr
   rust=json.loads(result.stdout.splitlines()[-1]);rust_history=rust.pop('history');rust_file=list((root/'vim-input').read_bytes());row={'initial':initial,'before':before,'command':command,'tail':tail,'native':native,'rust':rust,'native_history':history,'rust_history':rust_history,'native_undo_tree':tree,'native_file':native_file,'rust_file':rust_file,'observer':json.loads((root/'observer-exit.json').read_text())};row['matched']=native==rust and history==rust_history and native_file==rust_file==list((initial+'\n').encode());rows.append(row)
   if not row['matched']:failures.append(row)
   output.write_text(json.dumps({'observations':rows,'failures':failures},ensure_ascii=False,indent=2));print('shell IO history/global',command,repr(tail),'matched',row['matched'],flush=True)
assert not failures,len(failures)
print('Shell read/write complete states/history/original bytes/child input matched',len(rows))
