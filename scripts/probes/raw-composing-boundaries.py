#!/usr/bin/env python3
"""pipe由来の不正byteと合成文字をNativeのrange/物理captureへ照合する。"""
import json, subprocess, sys, tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from native_observation import read_native_json, run_with_idle_stdin

patterns=['.','.*','[^x]',r'\w',r'\W','[[:alpha:]]',r'\<',r'\>',r'\(.\)B','\u0301',r'.\@=.']
cases=[{'bytes':[65,value,204,129,66],'pattern':pattern,'start':start}
       for value in range(128,256) for pattern in patterns for start in [0,1,2]]
with tempfile.TemporaryDirectory(prefix='rust-vim-raw-composing-') as directory:
 root=Path(directory)
 (root/'cases.json').write_text(json.dumps(cases))
 for value in range(128,256):(root/str(value)).write_bytes(bytes([65,value,204,129,66,10]))
 (root/'probe.vim').write_text(r"""set enc=utf-8 nostmp
let cases=json_decode(join(readfile('cases.json'),"\n"))
function! Bytes(text)
 let out=[]
 if !empty(a:text)
  for at in range(0,strlen(a:text)-1)
   call add(out,char2nr(strpart(a:text,at,1),1))
  endfor
 endif
 return out
endfunction
let rows=[]
let previous=-1
for c in cases
 if previous != c.bytes[1]
  enew!
  execute 'read !cat '.c.bytes[1]
  let previous=c.bytes[1]
 endif
 let v:errmsg=''
 " count=1 keeps the whole line as context while choosing the start column.
 let m=matchstrpos(getline(2),c.pattern,c.start,1)
 call add(rows,{'error':!empty(v:errmsg),'range':m[1]<0?v:null:m[1:2],'bytes':Bytes(m[0])})
endfor
call writefile([json_encode(rows)],'native.json')
qa!
""")
 process=run_with_idle_stdin(['vim','-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe.vim'],
                             cwd=root,capture_output=True,check=True)
 native=read_native_json(root/'native.json',process,{'probe':'raw-composing-boundaries','cases':len(cases)})
 rust=json.loads(subprocess.check_output(['target/debug/examples/byte-regex-driver',str(root/'cases.json')],text=True))
 observations=[{'input':case,'native':n,'rust':r} for case,n,r in zip(cases,native,rust)]
 failures=[row for row in observations if row['native']!=row['rust']]
 Path('target/raw-composing-differential.json').write_text(json.dumps({'observed':len(observations),'observations':observations,'failures':failures},ensure_ascii=False))
 assert len(cases)==len(native)==len(rust)==4224
 assert not failures,failures[:3]
 print('Raw byte/composing ranges and physical capture bytes matched',len(cases))
