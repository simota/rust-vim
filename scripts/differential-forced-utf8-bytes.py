#!/usr/bin/env python3
"""Native UTF8の追加byte形を実load/saveとmetadataで比較する（Core表示は別件）。"""
import json,shutil,subprocess,tempfile
from pathlib import Path
cases=[b'\xe0\x80\x80',b'\xed\xa0\x80',b'\xf0\x80\x80\x80',b'\xf4\x90\x80\x80',b'\xf5\x80\x80\x80',b'\xf8\x88\x80\x80\x80',b'\xfc\x84\x80\x80\x80\x80',b'\x80\xbf',b'\xc2A',b'\xe3\x81A'];rows=[];output=Path('/tmp/rust-vim-forced-utf8-bytes.json');vim=shutil.which('vim')
for index,data in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-forced-utf8-bytes-') as d:
  root=Path(d);body=root/'body';body.write_bytes(data);saved=root/'saved';state=root/'state';script=root/'probe'
  script.write_text('set nofixeol\nedit ++enc=utf-8 '+str(body)+'\ncall writefile([json_encode({"codepoints":map(getline(1,"$"),"str2list(v:val,1)"),"fenc":&fenc,"ff":&ff,"eol":&eol,"bomb":&bomb})],"'+str(state)+'")\nwrite! '+str(saved)+'\nqa!\n')
  proc=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(script)],capture_output=True,timeout=10);assert proc.returncode==0,proc.stderr;native=json.loads(state.read_text());native_saved=list(saved.read_bytes());saved.unlink()
  (root/'program').write_text(json.dumps({'commands':['edit! ++enc=utf-8 '+str(body),'write! '+str(saved)],'observe_file_options':True}));proc=subprocess.run(['target/debug/examples/ex-driver',str(body),str(root/'program'),'--commands'],capture_output=True,text=True,timeout=10);assert proc.returncode==0,proc.stderr;rust=json.loads(proc.stdout.splitlines()[-1]);rust_saved=list(saved.read_bytes());row={'input':list(data),'native':native,'rust':rust,'native_saved':native_saved,'rust_saved':rust_saved,'scope':'load/save bytes and file metadata; nonstandard Core units/display remain required work'};rows.append(row);output.write_text(json.dumps(rows,indent=2))
  assert native_saved==rust_saved,row
  assert {k:v for k,v in native.items() if k!='codepoints'}==rust['file_options'],row
  assert body.read_bytes()==data
  print(index,'Native codepoints',native['codepoints'],'bytes/file metadata matched',flush=True)
assert len(rows)==10
