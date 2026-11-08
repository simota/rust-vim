#!/usr/bin/env python3
"""++bad読込後の上書き保護・別名保存・符号化失敗の原file保持を検証する。"""
import itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
rows=[];failures=[];output=Path('/tmp/rust-vim-file-bad-save.json')
for encoding,bad,force,same in itertools.product(['utf-8','cp932','euc-jp'],['keep','drop','X'],[False,True],[False,True]):
 with tempfile.TemporaryDirectory(prefix='rv-file-bad-save-') as d:
  root=Path(d);body=root/'body';saved=body if same else root/'saved';data=b'A\xffB\n';body.write_bytes(data)
  edit='edit! ++enc='+encoding+' ++bad='+bad+' '+str(body)
  command='write'+('!' if force else '')+' ++bad=X '+str(saved)
  (root/'probe').write_text('set enc=utf-8 nofixeol nofsync nobackup nowritebackup\n'+edit+'\nlet v:errmsg=""\nsilent! '+command+'\ncall writefile([json_encode({"error":v:errmsg,"readonly":&ro,"points":map(getline(1,"$"),"str2list(v:val,1)")})],"'+str(root/'native')+'")\nqa!\n')
  subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,check=True,capture_output=True,timeout=10)
  native=json.loads((root/'native').read_text());native_body=list(body.read_bytes());native_saved=list(saved.read_bytes()) if saved.exists() else None
  body.write_bytes(data)
  if not same:saved.unlink(missing_ok=True)
  (root/'program').write_text(json.dumps({'commands':[edit,command],'observe_file_options':True,'observe_message':True,'observe_native_codepoints':True}))
  proc=subprocess.run(['target/debug/examples/ex-driver',str(body),str(root/'program'),'--commands'],check=True,capture_output=True,text=True,timeout=10)
  rust=json.loads(proc.stdout.splitlines()[-1]);rust_body=list(body.read_bytes());rust_saved=list(saved.read_bytes()) if saved.exists() else None
  blocked=(bad!='keep' or encoding!='utf-8') and same and not force
  conversion_failure=bad=='keep' and encoding!='utf-8' and not blocked
  payload=data if bad=='keep' else b'AB\n' if bad=='drop' else b'AXB\n'
  expected_saved=(list(data) if same else None) if conversion_failure or blocked else list(payload)
  expected_body=list(data if conversion_failure or blocked or not same else payload)
  error=rust['message'] or ''
  matched=rust_saved==expected_saved and rust_body==expected_body and rust['text']==native['points'][0] and bool(native['error'])==(conversion_failure or blocked)
  if conversion_failure:matched=matched and '文字コードで表現できない' in error
  elif blocked:matched=matched and '往復変換' in error
  else:matched=matched and native_saved==rust_saved and native_body==rust_body
  row={'encoding':encoding,'bad':bad,'force':force,'same':same,'input':list(data),'native':native,'rust':rust,'native_body':native_body,'native_saved':native_saved,'rust_body':rust_body,'rust_saved':rust_saved,'expected_body':expected_body,'expected_saved':expected_saved,'conversion_failure':conversion_failure,'blocked':blocked,'matched':matched};rows.append(row)
  if not matched:failures.append(row)
  output.write_text(json.dumps({'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False,indent=2))
  print(encoding,bad,force,same,'matched',matched,flush=True)
assert len(rows)==36 and not failures,len(failures)
print('Bad policy save: 36 source-protection/copy/write-option states passed')
