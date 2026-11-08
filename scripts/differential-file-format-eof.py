#!/usr/bin/env python3
"""設計どおり末尾改行を保持し、Native既定の補完との差も固定する。"""
import itertools,json,shutil,subprocess,tempfile
from pathlib import Path
rows=[];output=Path('/tmp/rust-vim-file-format-eof.json');vim=shutil.which('vim')
for ff,verb in itertools.product(['unix','dos','mac'],['write','edit']):
 with tempfile.TemporaryDirectory(prefix='rust-vim-file-eof-') as d:
  root=Path(d);body=root/'body';body.write_bytes(b'A');results={};commands=[]
  for fixeol in [True,False]:
   saved=root/('saved-'+str(fixeol));script=root/'probe'
   command=('write! ++ff='+ff+' '+str(saved)) if verb=='write' else ('edit! ++ff='+ff+' '+str(body)+'\nwrite! '+str(saved))
   script.write_text('set '+('fixeol' if fixeol else 'nofixeol')+'\nedit '+str(body)+'\n'+command+'\nqa!\n')
   proc=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(script)],capture_output=True,timeout=10);assert proc.returncode==0,proc.stderr
   results[str(fixeol)]=list(saved.read_bytes())
  saved=root/'rust-saved';command=('write! ++ff='+ff+' '+str(saved)) if verb=='write' else None
  commands=[command] if command else ['edit! ++ff='+ff+' '+str(body),'write! '+str(saved)]
  (root/'program').write_text(json.dumps({'commands':commands}));proc=subprocess.run(['target/debug/examples/ex-driver',str(body),str(root/'program'),'--commands'],capture_output=True,text=True,timeout=10);assert proc.returncode==0,proc.stderr
  rust=list(saved.read_bytes());ending={'unix':b'\n','dos':b'\r\n','mac':b'\r'}[ff]
  assert results['True']==list(b'A'+ending)
  assert results['False']==rust==list(b'A')
  assert body.read_bytes()==b'A'
  rows.append({'ff':ff,'verb':verb,'native_default':results['True'],'native_preserve_eof':results['False'],'rust':rust});output.write_text(json.dumps(rows,indent=2));print(ff,verb,'EOF preserved and Native default difference verified',flush=True)
assert len(rows)==6
