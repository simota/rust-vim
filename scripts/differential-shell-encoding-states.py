#!/usr/bin/env python3
"""Latin1 shell入力をundo/redo・全register/mark・metadata・保存byteへ64条件で照合する。"""
import itertools,json,os,subprocess,tempfile
from pathlib import Path
from mapping_reference import native_state
os.environ['SHELL']='/bin/sh';rows=[];failures=[];output=Path('/tmp/rust-vim-shell-encoding-states.json')
profiles=[('japan','dos','日本\n'.encode()),('emoji','unix','A😀B'.encode()),('raw','mac',b'A\xffB\n'),('incomplete','dos',b'A\xe3\x81')]
scenarios=list(itertools.product(profiles,['write','filter'],[False,True],[False,True],['','u\x12']));assert len(scenarios)==64
for index,((name,ff,data),verb,binary,temporary,tail) in enumerate(scenarios):
 with tempfile.TemporaryDirectory(prefix='rv-shell-encoding-state-') as d:
  root=Path(d);body=root/'body';body.write_bytes(data);seed=root/'seed';initial_seed=b'base'+({'unix':b'\n','dos':b'\r\n','mac':b'\r'}[ff] if data.endswith(b'\n') else b'');seed.write_bytes(initial_seed);child=root/'child.py';got=root/'got';saved=root/'saved';initial='base\nlast'
  child.write_text('import sys\nfrom pathlib import Path\nPath('+repr(str(got))+').write_bytes(sys.stdin.buffer.read())\n'+('sys.stdout.buffer.write(b"kept\\n")\n' if verb=='filter' else ''))
  setup='set nofixeol nofsync nobackup nowritebackup fileencodings=utf-8,cp932,euc-jp,latin1 | setglobal nofixeol'
  prepare=':edit! ++enc=latin1 ++ff='+ff+' '+str(seed)+'\r:0read ++enc=utf-8 ++bad=keep ++ff=unix '+str(body)+'\r:$delete _\r:setlocal '+('bin' if binary else 'nobin')+'\r:set shell=/bin/sh '+('stmp' if temporary else 'nostmp')+'\r'
  prefix=prepare+'ma"zyygg';command=('write !' if verb=='write' else '%!')+'/usr/bin/python3 '+str(child);ack='\r' if verb=='write' else '';keys=prefix+':'+command+'\r'+ack+tail+':write! ++enc=utf-8 '+str(saved)+'\r'
  row={'profile':name,'ff':ff,'data':list(data),'verb':verb,'binary':binary,'temporary':temporary,'tail':tail,'keys':keys};rows.append(row)
  try:
   native=native_state(initial,setup,keys,root,time_steps={0:1},observed_options=['ff','fenc','eol','bomb','bin','fixeol'],filter_barriers={len(prefix+':'+command+'\r'+ack):1},native_codepoints=True,register_bytes=True)
   fixeol=native['options'].pop('fixeol');assert fixeol=={'local':0,'global':0};native_binary=native['options'].pop('bin');native_options={k:v['local'] for k,v in native.pop('options').items()};tree=native.pop('history');history={k:tree[k] for k in ['seq_cur','seq_last','save_cur','save_last','time_cur']}
   paths=[root/'vim-input',body,seed,saved];native_files={p.name:list(p.read_bytes()) for p in paths};native_child=list(got.read_bytes())
   assert (root/'vim-input').read_bytes()==(initial+'\n').encode() and body.read_bytes()==data and seed.read_bytes()==initial_seed;saved.unlink();got.unlink()
   program={'commands':[],'keys':prefix+':'+command+'\r'+tail+':write! ++enc=utf-8 '+str(saved)+'\r','physical_keys':True,'key_delay_ms':10,'time_steps':{'0':1},'observed_options':['bin'],'observe_file_options':True,'observe_native_text':True,'observe_native_codepoints':True,'observe_register_bytes':True};(root/'program').write_text(json.dumps(program))
   proc=subprocess.run(['target/debug/examples/ex-driver',str(root/'vim-input'),str(root/'program'),'--commands'],capture_output=True,text=True,timeout=10);assert proc.returncode==0,proc.stderr
   rust=json.loads(proc.stdout.splitlines()[-1]);rust_binary=rust.pop('options')['bin'];rust_options=rust.pop('file_options');rust_history=rust.pop('history');rust_files={p.name:list(p.read_bytes()) if p.exists() else None for p in paths};rust_child=list(got.read_bytes()) if got.exists() else None
   row.update(native=native,rust=rust,native_binary=native_binary,rust_binary=rust_binary,native_options=native_options,rust_options=rust_options,native_history=history,rust_history=rust_history,native_files=native_files,rust_files=rust_files,native_child=native_child,rust_child=rust_child,observer=json.loads((root/'observer-exit.json').read_text()))
   row['matched']=native==rust and native_binary==rust_binary and native_options==rust_options and history==rust_history and native_files==rust_files and native_child==rust_child
   if not row['matched']:failures.append(row)
   print(index,name,verb,binary,temporary,repr(tail),'matched',row['matched'],flush=True)
  except Exception as error:row['error']=str(error);raise
  finally:output.write_text(json.dumps({'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False,indent=2))
assert len(rows)==64 and not failures
print('Shell encoding complete states/history/physical bytes matched',len(rows))
