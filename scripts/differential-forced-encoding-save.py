#!/usr/bin/env python3
"""変換警告後の通常/強制・同名/別名保存をNativeと実byteで比較する。"""
import itertools,json,shutil,subprocess,tempfile
from pathlib import Path
rows=[];output=Path('/tmp/rust-vim-forced-encoding-save.json');vim=shutil.which('vim')
for encoding,force,same in itertools.product(['utf-8','cp932','euc-jp','latin1'],[False,True],[False,True]):
 with tempfile.TemporaryDirectory(prefix='rust-vim-encoding-save-') as d:
  root=Path(d);body=root/'body';data=b'A\xffB\n';body.write_bytes(data);saved=body if same else root/'saved';state=root/'state';script=root/'probe';command='write'+('!' if force else '')+' '+str(saved)
  script.write_text('set nofixeol\nedit ++enc='+encoding+' '+str(body)+'\nlet v:errmsg=""\nsilent! '+command+'\ncall writefile([json_encode({"error":v:errmsg,"readonly":&readonly,"modified":&modified,"fenc":&fenc,"codepoints":map(getline(1,"$"),"str2list(v:val,1)")})],"'+str(state)+'")\nqa!\n')
  proc=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(script)],capture_output=True,timeout=10);assert proc.returncode==0,proc.stderr;native=json.loads(state.read_text());native_saved=list(saved.read_bytes()) if saved.exists() else None;native_body=list(body.read_bytes())
  body.write_bytes(data)
  if not same:saved.unlink(missing_ok=True)
  (root/'program').write_text(json.dumps({'commands':['edit! ++enc='+encoding+' '+str(body),command],'observe_file_options':True,'observe_message':True,'observe_native_text':True}));proc=subprocess.run(['target/debug/examples/ex-driver',str(body),str(root/'program'),'--commands'],capture_output=True,text=True,timeout=10);assert proc.returncode==0,proc.stderr;rust=json.loads(proc.stdout.splitlines()[-1]);rust_saved=list(saved.read_bytes()) if saved.exists() else None;rust_body=list(body.read_bytes());rust_error='往復変換' in (rust['message'] or '')
  row={'encoding':encoding,'force':force,'same':same,'native':native,'rust':rust,'native_saved':native_saved,'rust_saved':rust_saved,'native_body':native_body,'rust_body':rust_body};rows.append(row);output.write_text(json.dumps(rows,ensure_ascii=False,indent=2))
  assert native_saved==rust_saved and native_body==rust_body,row
  assert bool(native['error'])==rust_error,row
  assert native['fenc']==rust['file_options']['fenc'],row
  assert native['codepoints']==[[ord(c) for c in line] for line in rust['text'].split('\n')],row
  if same and not force and encoding!='latin1':assert native_body==list(data) and rust_error
  print(encoding,force,same,'source protection/copy/bytes matched',flush=True)
assert len(rows)==16
