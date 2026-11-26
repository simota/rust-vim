#!/usr/bin/env python3
"""一時++badの読込・保存・シェルを全状態/履歴/実保存byteで比較する。"""
import itertools,json,os,subprocess,tempfile
from pathlib import Path
from mapping_reference import native_state
os.environ['SHELL']='/bin/sh';rows=[];failures=[];output=Path('/tmp/rust-vim-file-bad-states.json')
encodings=['utf-8','cp932','euc-jp']
data_cases=[('invalid',b'A\x80B\n'),('incomplete',b'A\xe6\x97')]
scenarios=[]
for encoding,bad,(data_name,data),verb,tail in itertools.product(encodings,['keep','drop','X'],data_cases,['read','edit','shell-read'],['','u\x12']):
 for temporary in ([True,False] if verb=='shell-read' else [True]):scenarios.append((encoding,bad,'unix',data_name,data,verb,tail,temporary))
for encoding,bad,ff,verb in itertools.product(encodings,['keep','drop','X'],['unix','dos','mac'],['write','shell-write']):
 for temporary in ([True,False] if verb=='shell-write' else [True]):scenarios.append((encoding,bad,ff,'write',b'unused',verb,'',temporary))
for index,(encoding,bad,ff,data_name,data,verb,tail,temporary) in enumerate(scenarios):
 with tempfile.TemporaryDirectory(prefix='rust-vim-file-format-') as d:
  root=Path(d);other=root/'other';other.write_bytes(data);child=root/'child.py';got=root/'got';saved=root/'saved';initial='  base\nsecond\nend';setup='set shell=/bin/sh '+('stmp' if temporary else 'nostmp')
  if verb.startswith('shell'):
   child.write_text('import sys\nfrom pathlib import Path\n'+('Path('+repr(str(got))+').write_bytes(sys.stdin.buffer.read())\n' if verb=='shell-write' else '')+'sys.stdout.buffer.write('+repr(data if verb=='shell-read' else b'')+')\n')
   command=('read' if verb=='shell-read' else 'write')+' ++ff='+ff+' ++enc='+encoding+' ++bad='+bad+' !/usr/bin/python3 '+str(child)
  else:command=verb+('!' if verb in ['edit','write'] else '')+' ++ff='+ff+' ++enc='+encoding+' ++bad='+bad+' '+str(other)
  acknowledge='\r' if verb=='shell-write' else ''
  prefix='majmbgg';keys=prefix+':'+command+'\r'+acknowledge+tail+':write! ++enc=utf-8 ++bad='+bad+' '+str(saved)+'\r'
  row={'encoding':encoding,'bad':bad,'data_name':data_name,'ff':ff,'data':list(data),'verb':verb,'tail':tail,'temporary':temporary,'keys':keys};rows.append(row)
  try:
   native=native_state(initial,setup+' fileencodings=utf-8,cp932,euc-jp,latin1 nofixeol',keys,root,
                       time_steps={0:1},observed_options=['ff','fenc','eol','bomb'],
                       filter_barriers={len(prefix+':'+command+'\r'+acknowledge):1} if verb.startswith('shell') else None,
                       finish_normal_observation=True)
   native_options={k:v['local'] for k,v in native.pop('options').items()};tree=native.pop('history');history={k:tree[k] for k in ['seq_cur','seq_last','save_cur','save_last','time_cur']}
   paths=[root/'vim-input',other,saved];native_files={p.name:list(p.read_bytes()) for p in paths};native_child=list(got.read_bytes()) if got.exists() else None
   (root/'vim-input').write_text(initial+'\n');other.write_bytes(data);saved.unlink();got.unlink(missing_ok=True)
   program={'commands':[setup],'keys':prefix+':'+command+'\r'+tail+':write! ++enc=utf-8 ++bad='+bad+' '+str(saved)+'\r','setup_as_keys':True,'physical_keys':True,'key_delay_ms':10,'time_steps':{'0':1},'observe_file_options':True,'observe_native_text':True};(root/'program').write_text(json.dumps(program))
   proc=subprocess.run(['target/debug/examples/ex-driver',str(root/'vim-input'),str(root/'program'),'--commands'],capture_output=True,text=True,timeout=10);assert proc.returncode==0,proc.stderr
   rust=json.loads(proc.stdout.splitlines()[-1]);rust_options=rust.pop('file_options');rust_history=rust.pop('history');rust_files={p.name:list(p.read_bytes()) if p.exists() else None for p in paths};rust_child=list(got.read_bytes()) if got.exists() else None
   row.update(native=native,rust=rust,native_options=native_options,rust_options=rust_options,native_history=history,rust_history=rust_history,native_files=native_files,rust_files=rust_files,native_child=native_child,rust_child=rust_child,observer=json.loads((root/'observer-exit.json').read_text()))
   row['matched']=native==rust and native_options==rust_options and history==rust_history and native_files==rust_files and native_child==rust_child
   if not row['matched']:failures.append(row)
   print(index,encoding,verb,data_name,ff,temporary,repr(tail),'matched',row['matched'],flush=True)
  except Exception as error:row['error']=str(error);raise
  finally:output.write_text(json.dumps({'observations':rows,'failures':failures},ensure_ascii=False,indent=2))
assert not failures,len(failures)
assert len(rows)==225
print('Temporary bad policy complete states/history/bytes matched',len(rows))
