#!/usr/bin/env python3
"""++badの全printable ASCIIと不正/別名指定をNativeへ比較する。"""
import json,shutil,subprocess,tempfile
from pathlib import Path
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
with tempfile.TemporaryDirectory(prefix='rv-bad-ascii-') as d:
 root=Path(d);(root/'source').write_bytes(b'A\x80B');(root/'base').write_text('base\n');values=[chr(c) for c in range(33,127)]+['','xx','é','あ','KEEP','DROP','KeEp','keepx',r'\?',r'\ '];(root/'values').write_text(json.dumps(values))
 (root/'probe').write_text('''set enc=utf-8 nofixeol
let result=[]
for value in json_decode(join(readfile('values'),"\\n"))
 enew!
 call setline(1,'base')
 let v:errmsg=''
 silent! execute 'edit! ++enc=utf-8 ++bad='.value.' source'
 call add(result,{'value':value,'error':v:errmsg,'text':str2list(getline(1),1)})
endfor
call writefile([json_encode(result)],'result')
qa!
''')
 subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,check=True)
 rows=json.loads((root/'result').read_text());fail=[]
 for row in rows:
  command='edit! ++enc=utf-8 ++bad='+row['value']+' '+str(root/'source')
  (root/'program').write_text(json.dumps({'commands':[command],'observe_native_codepoints':True,'observe_message':True}))
  proc=subprocess.run(['target/debug/examples/ex-driver',str(root/'base'),str(root/'program'),'--commands'],capture_output=True,text=True,check=True)
  actual=json.loads(proc.stdout.splitlines()[-1]);row['rust']={'text':actual['text'],'message':actual['message']};row['matched']=row['text']==actual['text']
  if not row['matched']:fail.append(row)
 Path('/tmp/rust-vim-file-bad-syntax.json').write_text(json.dumps({'observed':len(rows),'observations':rows,'failures':fail},indent=2));print('Bad option syntax',len(rows),'failures',len(fail));assert len(rows)==104 and not fail
