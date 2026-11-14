#!/usr/bin/env python3
"""binary省略形と直結filename/shell/bar/commentを50件比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995';driver=str(Path('target/debug/examples/ex-driver').resolve());rows=[];fail=[]
with tempfile.TemporaryDirectory(prefix='rv-next-bin-syntax-') as d:
 p=Path(d);current=p/'current';other=p/'other';saved=p/'saved';other.write_bytes(b'X\n')
 cases=list(itertools.product(['bin','bina','binar','binary','nobin','nobina','nobinar','nobinary','binaryx','bin_'],['file','shell','bar']))
 cases+=list(itertools.product(['bin','bina','binar','binary','nobin','nobina','nobinar','nobinary','binaryx','bin_'],['digit','comment']))
 (p/'42').write_bytes(b'X\n')
 for flag,form in cases:
  current.write_bytes(b'base\n');cmd='read ++'+flag+(' '+str(other) if form=='file' else '!cat '+str(other) if form=='shell' else '|setlocal nobin' if form=='bar' else '42' if form=='digit' else '"comment')
  (p/'probe').write_text('set enc=utf-8 nofixeol nofsync nobackup nowritebackup\nlet v:errmsg=""\nredir => output\nsilent! '+cmd+'\nredir END\nlet result={"error":v:errmsg,"output":output,"bin":&bin,"text":getline(1,"$")}\ncall writefile([json_encode(result)],"'+str(p/'result')+'")\nsilent! write! '+str(saved)+'\nqa!\n')
  proc=subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(p/'probe'),str(current)],capture_output=True,cwd=p);ref=json.loads((p/'result').read_text());native_saved=list(saved.read_bytes());saved.unlink()
  (p/'program').write_text(json.dumps({'commands':[cmd],'observe_message':True,'observed_options':['bin'],'observe_native_text':True}));rust=json.loads(subprocess.check_output([driver,str(current),str(p/'program'),'--commands'],text=True,cwd=p).splitlines()[-1])
  report=ref['output'].splitlines()[-1] if not ref['error'] and ref['output'].splitlines() else None
  rust_error=bool(rust['message']) and rust['message']!=report
  matched=rust['text']=='\n'.join(ref['text']) and rust['options']['bin']['local']==ref['bin'] and rust_error==bool(ref['error']);row={'flag':flag,'form':form,'command':cmd,'native':ref,'native_saved':native_saved,'rust':rust,'matched':matched};rows.append(row)
  (p/'program').write_text(json.dumps({'commands':[cmd,'write! '+str(saved)]}));subprocess.run([driver,str(current),str(p/'program'),'--commands'],cwd=p,capture_output=True,text=True,check=True);row['rust_saved']=list(saved.read_bytes()) if saved.exists() else None;saved.unlink(missing_ok=True);row['matched']=matched and row['rust_saved']==native_saved
  if not row['matched']:fail.append(row)
Path('/tmp/rust-vim-binary-syntax.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':fail},ensure_ascii=False));print('Binary syntax',len(rows),'failures',len(fail));assert len(rows)==50 and not fail
