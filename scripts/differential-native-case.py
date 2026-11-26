#!/usr/bin/env python3
"""不正byte捕捉とVisual小文字化を原byte/cursor/undo-redoで固定Vimと照合する。"""
import json,subprocess,tempfile,sys
from pathlib import Path

from native_observation import read_native_json, run_with_idle_stdin

family=sys.argv[1];assert family in {'capture','visual'};cases=[]
version=subprocess.check_output(['vim','--version'],text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
assert len(version.splitlines()) > 1
def encode(v,w):
 t=[]
 for _ in range(w-1):t.append(0x80|(v&63));v>>=6
 return bytes([((0xff<<(8-w))&255)|v,*reversed(t)])
if family=='capture':
 payloads=[bytes([v]) for v in range(128,256)]+[b'\xe0\x80',b'\xed\xa0',b'\xf0\x80\x80',b'\xfc\x80\x80',b'\xe0\xcc\x81',b'\xff\xcc\x81']
 for payload in payloads:
  for replacement in ['[&]',r'\U&',r'\L&']:
   for suffix in ['', 'u', 'u\x12']:cases.append({'bytes':list(b'A'+payload+b'B\n'),'operation':'%s/./'+replacement+'/g','suffix':suffix})
else:
 values=[0,1,9,10,13,32,65,127,128,255,0x301,0x3b1,0x65e5,0xd800,0xffff,0x10000,0x10ffff,0x110000,0x200000,0x4000000,0x7fffffff,90,97,0x391,0x212a,0x130,0x1e9e]
 units=list(dict.fromkeys(encode(v,w) for w in range(2,7) for v in values if v < (1<<(5*w+1))))
 for payload in units:
  for tail in [b'', '\u0345'.encode()]:
   for operation in ['normal! Vu','normal! 0lvu']:
    for suffix in ['', 'u','u\x12']:cases.append({'bytes':list(b'A'+payload+tail+b'B\n'),'operation':operation,'suffix':suffix})
with tempfile.TemporaryDirectory(prefix='rust-vim-native-case-') as directory:
 root=Path(directory);(root/'cases.json').write_text(json.dumps(cases))
 for n,c in enumerate(cases):
  (root/str(n)).write_bytes(b'base\n' if family=='capture' else bytes(c['bytes']))
  (root/(str(n)+'.payload')).write_bytes(bytes(c['bytes']))
 native_code=r'''
set enc=utf-8 fencs=utf-8 ffs=unix nofsync nobackup nowritebackup nofixeol nostmp
let cases=json_decode(join(readfile('cases.json'),"\n"))
let rows=[]
for i in range(0,len(cases)-1)
 execute 'edit! ++enc=utf-8 ++ff=unix '.i
 if CAPTURE
  execute 'read !cat '.i.'.payload'
 endif
 let v:errmsg=''
 execute cases[i].operation
 if !empty(cases[i].suffix)
  execute 'normal! '.cases[i].suffix
 endif
 let row={'cursor':getpos('.')[1:2],'error':v:errmsg}
 write!
 let row.bytes=blob2list(readblob(string(i)))
 call add(rows,row)
 bwipeout!
endfor
call writefile([json_encode(rows)],'native.json')
qa!
'''.replace('CAPTURE','1' if family=='capture' else '0')
 (root/'native.vim').write_text(native_code)
 run_reference=run_with_idle_stdin if family=='capture' else subprocess.run
 process=run_reference(['vim','-Nu','NONE','-N','-n','-i','NONE','-es','-S','native.vim'],
                       cwd=root,capture_output=True,check=True)
 native=read_native_json(root/'native.json',process,{'probe':'native-case','family':family,'cases':len(cases)})
 rows=[];failures=[]
 for i,(case,expected) in enumerate(zip(cases,native)):
  source=root/str(i);source.write_bytes(b'base\n' if family=='capture' else bytes(case['bytes']))
  commands=['set nostmp','read !cat '+str(root/(str(i)+'.payload'))] if family=='capture' else ['edit! ++enc=utf-8 ++ff=unix %']
  commands += [case['operation']]+(['normal! '+case['suffix']] if case['suffix'] else [])+['write!']
  (root/'program').write_text(json.dumps({'commands':commands,'keys':''}))
  actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(source),str(root/'program'),'--commands'],text=True,timeout=10))
  row={'case':case,'native':expected,'rust_cursor':actual['cursor'],'rust_bytes':list(source.read_bytes())};row['matched']=expected['bytes']==row['rust_bytes'] and expected['cursor']==row['rust_cursor'];rows.append(row)
  if not row['matched']:failures.append(row)
  if i%100==0:print(family,i,len(cases),'failures',len(failures),flush=True)
 d={'observed':len(rows),'observations':rows,'failures':failures};Path('target/native-case-'+family+'-differential.json').write_text(json.dumps(d,ensure_ascii=False,indent=2))
 assert len(rows)==len(native)==len(cases)==(1206 if family=='capture' else 1356)
 assert not failures, failures[:2]
 print('NATIVE_CASE_MATRIX_PASSED',family,len(rows))
