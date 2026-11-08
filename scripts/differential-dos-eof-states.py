#!/usr/bin/env python3
"""DOS Ctrl-Z EOFのlogical-empty/undo/metadataとshellを144全状態で比較する。"""
import itertools,json,os,subprocess,tempfile
from pathlib import Path
from mapping_reference import native_state
os.environ['SHELL']='/bin/sh';rows=[];failures=[];output=Path('/tmp/rust-vim-dos-eof-states.json')
data_cases=[('tail',b'A\r\n\x1a'),('solo',b'\x1a'),('bom',b'\xef\xbb\xbf\x1a'),('same-line',b'A\x1a')]
scenarios=[]
for (name,data),verb,binary,ff,tail in itertools.product(data_cases,['read','edit','tempfile','pipe'],[False,True],['dos','unix'],['','u\x12']):
 scenarios.append(('utf-8',ff,name,data,verb if verb in ['read','edit'] else 'shell-read',tail,verb!='pipe',None,binary))
for (name,data),verb,binary,tail in itertools.product(data_cases[1:3],['read','edit'],[False,True],['','u\x12']):
 scenarios.append(('utf-8','dos',name,data,verb,tail,True,'',binary))
assert len(scenarios)==144
for index,(encoding,ff,data_name,data,verb,tail,temporary,initial_override,binary) in enumerate(scenarios):
 with tempfile.TemporaryDirectory(prefix='rust-vim-file-format-') as d:
  root=Path(d);other=root/'other';other.write_bytes(data);child=root/'child.py';got=root/'got';saved=root/'saved';initial='base\nlast';setup='set shell=/bin/sh '+('stmp' if temporary else 'nostmp')+' | setlocal '+('bin' if binary else 'nobin')
  if initial_override is not None:initial=initial_override
  if verb.startswith('shell'):
   child.write_text('import sys\nfrom pathlib import Path\n'+('Path('+repr(str(got))+').write_bytes(sys.stdin.buffer.read())\n' if verb=='shell-write' else '')+'sys.stdout.buffer.write('+repr(data if verb=='shell-read' else b'')+')\n')
   command=('read' if verb=='shell-read' else 'write')+' ++edit '+('++bin' if binary else '++nobin')+' ++ff='+ff+' ++enc='+encoding+' !/usr/bin/python3 '+str(child)
  else:command=verb+('!' if verb in ['edit','write'] else '')+' ++edit '+('++bin' if binary else '++nobin')+' ++ff='+ff+' ++enc='+encoding+' '+str(other)
  acknowledge='\r' if verb=='shell-write' else ''
  prefix='majmbgg';keys=prefix+':'+command+'\r'+acknowledge+tail+':write! ++enc=utf-8 '+str(saved)+'\r'
  row={'binary':binary,'encoding':encoding,'initial':initial,'data_name':data_name,'ff':ff,'data':list(data),'verb':verb,'tail':tail,'temporary':temporary,'keys':keys};rows.append(row)
  try:
   native=native_state(initial,setup+' fileencodings=utf-8,cp932,euc-jp,latin1 nofixeol | setglobal nofixeol',keys,root,time_steps={0:1},observed_options=['ff','fenc','eol','bomb','bin','fixeol'],filter_barriers={len(prefix+':'+command+'\r'+acknowledge):1} if verb.startswith('shell') else None)
   native_fixeol=native['options'].pop('fixeol');assert native_fixeol=={'global':0,'local':0};native_binary=native['options'].pop('bin');native_options={k:v['local'] for k,v in native.pop('options').items()};tree=native.pop('history');history={k:tree[k] for k in ['seq_cur','seq_last','save_cur','save_last','time_cur']}
   paths=[root/'vim-input',other,saved];native_files={p.name:list(p.read_bytes()) for p in paths};native_child=list(got.read_bytes()) if got.exists() else None
   initial_bytes=(initial+('\n' if initial else '')).encode();assert native_files['vim-input']==list(initial_bytes);(root/'vim-input').write_bytes(initial_bytes);assert (root/'vim-input').read_bytes()==initial_bytes;other.write_bytes(data);saved.unlink();got.unlink(missing_ok=True)
   program={'commands':[setup],'keys':prefix+':'+command+'\r'+tail+':write! ++enc=utf-8 '+str(saved)+'\r','setup_as_keys':True,'physical_keys':True,'key_delay_ms':10,'time_steps':{'0':1},'observed_options':['bin'],'observe_file_options':True,'observe_native_text':True};(root/'program').write_text(json.dumps(program))
   proc=subprocess.run(['target/debug/examples/ex-driver',str(root/'vim-input'),str(root/'program'),'--commands'],capture_output=True,text=True,timeout=10);assert proc.returncode==0,proc.stderr
   rust=json.loads(proc.stdout.splitlines()[-1]);rust_binary=rust.pop('options')['bin'];rust_options=rust.pop('file_options');rust_history=rust.pop('history');rust_files={p.name:list(p.read_bytes()) if p.exists() else None for p in paths};rust_child=list(got.read_bytes()) if got.exists() else None
   row.update(native_fixeol=native_fixeol,native_binary=native_binary,rust_binary=rust_binary,native=native,rust=rust,native_options=native_options,rust_options=rust_options,native_history=history,rust_history=rust_history,native_files=native_files,rust_files=rust_files,native_child=native_child,rust_child=rust_child,observer=json.loads((root/'observer-exit.json').read_text()))
   row['matched']=native_binary==rust_binary and native==rust and native_options==rust_options and history==rust_history and native_files==rust_files and native_child==rust_child
   if not row['matched']:failures.append(row)
   print(index,encoding,verb,data_name,ff,temporary,repr(tail),'matched',row['matched'],flush=True)
  except Exception as error:row['error']=str(error);raise
  finally:output.write_text(json.dumps({'observations':rows,'failures':failures},ensure_ascii=False,indent=2))
assert not failures,len(failures)
assert len(rows)==144
print('DOS EOF complete states/history/physical bytes matched',len(rows))
