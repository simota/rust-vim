#!/usr/bin/env python3
"""Native UTF8の2〜6byte文字値・原byte範囲・検索開始を固定Vimと照合する。"""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
vim = shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
def native_utf8(value, width):
    continuation=[]
    rest=value
    for _ in range(width-1):
        continuation.append(0x80 | (rest & 63)); rest >>= 6
    return bytes([(0xff << (8-width)) & 255 | rest, *reversed(continuation)])
values=[0,1,9,10,13,32,65,127,128,255,0x301,0x3b1,0x65e5,0xd800,0xffff,0x10000,0x10ffff,0x110000,0x200000,0x4000000,0x7fffffff]
units=[native_utf8(v,w) for w in range(2,7) for v in values if v < (1 << (5*w+1))]
assert len(units)==85
patterns=['.','.*','.*B','B','@','A@B','^A.B$','[[:alpha:]]','[^x]',r'\w',r'\<B',r'\(A.\)B',r'.\@=.',r'\(.\)\1',r'\%d10']
cases=[]
for pair in units:
 for source in [pair,b'A'+pair+b'B',pair*2,b'A'+pair+'\u0301B'.encode()]:
  for pattern in patterns:
   for start in sorted({0,1 if source.startswith(b'A') else 0}):cases.append({'bytes':list(source),'pattern':pattern,'start':start})
for pair in units:
 for source in [b'A'+pair+b'X\nB',pair+b'\n'+pair]:
  for pattern in patterns+['X','$','^',r'\n',r'\_.']:
   for start in sorted({0,1 if source.startswith(b'A') else 0}):cases.append({'bytes':list(source),'pattern':pattern,'start':start,'buffer_search':True,'cursor_start':True})
patterns=['α','α'+r'\c','日'+r'\c','A�B'+r'\c','Aα'+r'\c','.', '[^x]', '[�]', '[^�]', r'\w', r'\W', r'\k',r'\K',r'\p',r'\P',r'\f',r'\F',r'\i',r'\I']
for name in ['alpha','alnum','print','graph','cntrl','punct','space','blank','lower','upper','keyword','ident','fname']:
 patterns += ['[[:'+name+':]]','[^[:'+name+':]]']
patterns += ['AαB','AαB'+r'\c','AAAB'+r'\c','A日B'+r'\c',r'\(A.\)B',r'\(.\)\1',r'\(.\)\1\c',r'\<B',r'\>B',r'^A.B$']
assert len(cases) == 12750
for unit in units:
 for source in [unit,b'A'+unit+b'B',unit*2,b'A'+unit+'\u0301B'.encode()]:
  for pattern in patterns:
   cases.append({'bytes':list(source),'pattern':pattern,'start':0})
patterns=[r'\(.\)\1',r'\(.\)\1\c',r'^\(.\)\1$',r'^\(.\)\1$\c']
assert len(cases) == 31450
for value in values:
 forms=[native_utf8(value,w) for w in range(2,7) if value < (1 << (5*w+1))]
 if value <= 0x10ffff and not 0xd800<=value<=0xdfff:
  forms += [chr(value).encode()]
 for left in forms:
  for right in forms:
   for pattern in patterns:
    cases.append({'bytes':list(left+right),'pattern':pattern,'start':0})
patterns=[r'\(.\)\1',r'\(.\)\1\c',r'^\(.\)\1$',r'^\(.\)\1$\c']
assert len(cases) == 33630
for left_value,right_value in [(65,97),(97,65),(0x391,0x3b1),(0x3b1,0x391),(0x212a,107),(0xdf,0x1e9e)]:
 left_forms=[native_utf8(left_value,w) for w in range(2,7) if left_value < (1 << (5*w+1))]+[chr(left_value).encode()]
 right_forms=[native_utf8(right_value,w) for w in range(2,7) if right_value < (1 << (5*w+1))]+[chr(right_value).encode()]
 for left in left_forms:
  for right in right_forms:
   for pattern in patterns:
    cases.append({'bytes':list(left+right),'pattern':pattern,'start':0})
with tempfile.TemporaryDirectory(prefix='rust-vim-native-utf8-regex-next-') as directory:
    root = Path(directory)
    (root / 'cases.json').write_text(json.dumps(cases))
    for index, case in enumerate(cases):
        (root / str(index)).write_bytes(bytes(case['bytes']) + b'\n')
    (root / 'probe.vim').write_text(r'''
set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos
function! Bytes(text)
 let out=[]
 if !empty(a:text)
  for at in range(0,strlen(a:text)-1)
   call add(out,char2nr(strpart(a:text,at,1),1))
  endfor
 endif
 return out
endfunction
let cases=json_decode(join(readfile('cases.json'),"\n"))
let out=[]
for index in range(0,len(cases)-1)
 execute 'edit! ++enc=utf-8 ++ff=unix '.index
 let v:errmsg=''
 let c=cases[index]
 if get(c,'buffer_search',0)
  call cursor(1,c.start+1)
  " Regex.findのstart引数と同じく、指定列をNFAの開始列とする。
  " 通常検索は行頭の一致を取得してから選ぶ別のEngine経路で検証する。
  let pos=searchpos(c.pattern,'cnWz')
  let first=v:null
  if pos[0]>0
   let first=pos[1]-1
   for row in range(1,pos[0]-1)
    let first+=strlen(getline(row))+1
   endfor
  endif
  call add(out,{'error':!empty(v:errmsg),'start':first})
  bwipeout!
  continue
 endif
 let m=matchstrpos(getline(1),c.pattern,c.start)
 call add(out,{'error':!empty(v:errmsg),'range':m[1]<0?v:null:m[1:2],'bytes':map(Bytes(m[0]),'v:val == 10 ? 0 : v:val')})
 bwipeout!
endfor
call writefile([json_encode(out)],'native.json')
qa!
''')
    subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe.vim'],cwd=root,check=True)
    native = json.loads((root / 'native.json').read_text())
    rust = json.loads(subprocess.check_output(['target/debug/examples/byte-regex-driver', str(root / 'cases.json')],text=True))
assert len(cases) == len(native) == len(rust) == 34446
observations = [{'case': i, 'input': case, 'native': reference, 'rust': actual}
                for i,(case,reference,actual) in enumerate(zip(cases,native,rust))]
# 数値文字は既存のdocs/regex-coverage.mdの%構文方針により明示拒否する。
for item in observations:
    pattern = item['input']['pattern']
    unsupported = {r'\%d10', r'\k', r'\K', r'\p', r'\P', r'\f', r'\F', r'\i', r'\I'}
    unsupported.update('['+prefix+'[:'+name+':]]' for prefix in ['', '^'] for name in ['keyword','ident','fname'])
    item['rejected'] = pattern in unsupported
failures = [case for case in observations if
            (case['rust'] != {'error': True} if case['rejected'] else case['native'] != case['rust'])]
Path('target/native-utf8-regex-differential.json').write_text(json.dumps({'vim_version':version,'vim_executable':vim,
    'observed':len(cases),'observations':observations,'failures':failures},ensure_ascii=False))
assert not failures, failures[:3]
print(f'Native UTF8 regex: {sum(not c["rejected"] and not c["input"].get("buffer_search", False) for c in observations)} ranges/physical capture bytes; '
      f'{sum(not c["rejected"] and c["input"].get("buffer_search", False) for c in observations)} buffer start positions matched; '
      f'{sum(c["rejected"] for c in observations)} explicit rejections')
