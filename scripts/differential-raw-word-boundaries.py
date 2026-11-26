#!/usr/bin/env python3
"""原byte・合成文字・Arabicの単語境界をNativeの範囲/物理captureへ照合する。"""
import json, subprocess, tempfile
from pathlib import Path

from native_observation import read_native_json, run_with_idle_stdin

patterns=[r'\<',r'\>',r'\<.\+',r'\w\+',r'\W\+','.',r'\(.\)B',r'.\@=.']
sources=[]
for value in range(128,256):
 for mark in ['\u0301','\u0345','\u0301\u0345']:
  for count in [1,2,7]:sources.append(b'A'+bytes([value])+mark.encode()*count+b'B')
for prefix in [b'A',b' ',b'',b'\xd9\x84\xd8\xa7']:
 for raw in [b'\x80',b'\xc0\x80',b'\xe0\x81\x81',b'\xed\xa0\x80',b'\xfc\x84\x80\x80\x80\x80']:
  for tail in ['\u0301B','\u0644\u0627B',' B']:sources.append(prefix+raw+tail.encode())
cases=[]
for source_index,source in enumerate(sources):
 offsets=[];offset=0
 for c in source.decode('utf-8','surrogateescape'):
  offsets.append(offset);offset+=len(c.encode('utf-8','surrogateescape'))
 for pattern in patterns:
  for start in sorted({0,*offsets[:3],offsets[-1]}):
   cases.append({'source_index':source_index,'bytes':list(source),'pattern':pattern,'start':start})
assert len(cases)==38768
for payload in [b'\x80',b'\xb5',b'\xc0',b'\xe0',b'\xff',b'\xc0\x8a',b'\xe0\x81\x81',b'\xed\xa0\x80',b'\xf8\x88\x80\x80\x80',b'\xfe']:
 for tail in [b'',b'\xcc\x81',b'\xcc\x81'*2,b'\xd9\x84\xd8\xa7']:
  source=b'A'+payload+tail+b'B';index=len(sources);sources.append(source)
  for keyword in ['@,48-57,_,192-255','@','','1-255','@,^a-z','35','a-z','@,45']:
   for pattern in [r'\<',r'\>',r'\<.\+',r'\(\<.\)\@=.']:
    for start in [0,1,len(source)-1]:
     cases.append({'source_index':index,'bytes':list(source),'keyword':keyword,'pattern':pattern,'start':start})
with tempfile.TemporaryDirectory(prefix='rust-vim-raw-composing-') as directory:
 root=Path(directory)
 (root/'cases.json').write_text(json.dumps(cases))
 for i,source in enumerate(sources):(root/str(i)).write_bytes(source+b'\n')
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
 if previous != c.source_index
  enew!
  execute 'read !cat '.c.source_index
  let previous=c.source_index
 endif
 execute 'setlocal iskeyword='.get(c,'keyword','@,48-57,_,192-255')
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
 native=read_native_json(root/'native.json',process,{'probe':'raw-word-boundaries','cases':len(cases)})
 rust=json.loads(subprocess.check_output(['target/debug/examples/byte-regex-driver',str(root/'cases.json')],text=True))
 observations=[{'input':case,'native':n,'rust':r} for case,n,r in zip(cases,native,rust)]
 failures=[row for row in observations if row['native']!=row['rust']]
 Path('target/raw-word-boundary-differential.json').write_text(json.dumps({'observed':len(observations),'observations':observations,'failures':failures},ensure_ascii=False))
 assert len(sources)==1252
 assert len(cases)==len(native)==len(rust)==42608
 assert not failures,failures[:3]
 print('Raw byte/composing ranges and physical capture bytes matched',len(cases))
