#!/usr/bin/env python3
"""Native UTF8の置換後のcursor・実保存byte・undo/redoを固定Vimへ照合する。"""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

vim = shutil.which('vim')
version = subprocess.check_output([vim,'--version'],text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
commands = [r'%s/./[&]/g', r'%s/\(.\)/[\1]/g', r'%s/\(.*\)/\u&/g',
            r'%s/\(.*\)/\U&/', r'%s/\(.*\)/\L&/', r'%s/\(.\)/\u\1a/g',
            r'%s/\(.\)/\1\r/g', r'%s/\(.\)/\1\\X/g', r'%s/\(.\)/\1\n/g',
            r'%s/\(\_.*\)/[&]/']
def native_utf8(value, width):
    continuation=[]
    rest=value
    for _ in range(width-1):
        continuation.append(0x80 | (rest & 63)); rest >>= 6
    return bytes([(0xff << (8-width)) & 255 | rest, *reversed(continuation)])
values=[0,1,9,10,13,32,65,127,128,255,0x301,0x3b1,0x65e5,0xd800,0xffff,0x10000,0x10ffff,0x110000,0x200000,0x4000000,0x7fffffff]
units=[native_utf8(v,w) for w in range(2,7) for v in values if v < (1 << (5*w+1))]
assert len(units)==85
cases=[]
for pair in units:
 for source in [b'A'+pair+b'B\n', b'A'+pair+'\u0345B\n'.encode(), b'A'+pair+b'X\nB\n']:
  for command in commands:
   cases.append({'input':list(source),'command':command,'suffix':''})
for pair in units:
 for command in [r'%s/./[&]/g',r'%s/\(.*\)/\U&/']:
  for suffix in ['u','u\x12']:
   cases.append({'input':list(b'A'+pair+b'B\n'),'command':command,'suffix':suffix})
with tempfile.TemporaryDirectory(prefix='rust-vim-overlong-substitute-') as directory:
    root=Path(directory)
    (root/'cases.json').write_text(json.dumps(cases))
    for index,case in enumerate(cases):
        (root/str(index)).write_bytes(bytes(case['input']))
        (root/(str(index)+'.keys')).write_text(':edit! ++enc=utf-8 ++ff=unix %\r:'+case['command']+'\r'+case['suffix']+':w!\r')
    (root/'probe.vim').write_text(r'''
set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup
let cases=json_decode(join(readfile('cases.json'),"\n"))
let out=[]
for index in range(0,len(cases)-1)
 set noreadonly
 execute 'edit! ++enc=utf-8 ++ff=unix '.index
 call cursor(1,1)
 let v:errmsg=''
 silent! execute cases[index].command
 if !empty(cases[index].suffix)
  execute 'normal! '.cases[index].suffix
 endif
 let item={'cursor':[line('.'),col('.')],'error':v:errmsg}
 silent write!
 let item.bytes=blob2list(readblob(index))
 call add(out,item)
 bwipeout!
endfor
call writefile([json_encode(out)],'native.json')
qa!
''')
    subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe.vim'],cwd=root,check=True)
    native=json.loads((root/'native.json').read_text())
    observations=[]
    failures=[]
    for index,(case,reference) in enumerate(zip(cases,native)):
        path=root/str(index)
        path.write_bytes(bytes(case['input']))
        actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(path),str(root/(str(index)+'.keys'))],text=True,timeout=10))
        item={'case':index,'input':case,'native':reference,'rust':actual,'rust_bytes':list(path.read_bytes())}
        observations.append(item)
        if reference['cursor']!=actual['cursor'] or reference['bytes']!=item['rust_bytes']:
            failures.append(item)
        if index%100==0: print(f'Native UTF8 substitute {index}/{len(cases)}, failures {len(failures)}',flush=True)
assert len(cases)==len(native)==len(observations)==2890
Path('target/native-utf8-substitute-differential.json').write_text(json.dumps({'vim_executable':vim,'vim_version':version,
    'observed':len(cases),'observations':observations,'failures':failures},ensure_ascii=False))
assert not failures,failures[:2]
print(f'Native UTF8 substitute: {len(cases)} cursors and actual saved bytes matched; undo/redo included')
