#!/usr/bin/env python3
"""非正規ASCIIの検索開始hint/文字値/原byte範囲を固定Vimと照合する。"""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
vim = shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
patterns = ['.', '.*', '.*B', 'B', '@', 'A@B', '^A.B$', '[[:alpha:]]', '[^x]', r'\w', r'\<B', r'\(A.\)B', r'.\@=.', r'\(.\)\1', r'\%d10']
cases = []
for value in range(128):
    pair = bytes([0xc0 | (value >> 6), 0x80 | (value & 63)])
    for source in [pair, b'A' + pair + b'B', pair * 2, b'A' + pair + '\u0301B'.encode()]:
        for pattern in patterns:
            for start in sorted({0, 1 if source.startswith(b'A') else 0}):
                cases.append({'bytes': list(source), 'pattern': pattern, 'start': start})
buffer_patterns = patterns + ['X', '$', '^', r'\n', r'\_.']
for value in range(128):
    pair = bytes([0xc0 | (value >> 6), 0x80 | (value & 63)])
    for source in [b'A' + pair + b'X\nB', pair + b'\n' + pair]:
        for pattern in buffer_patterns:
            for start in sorted({0, 1 if source.startswith(b'A') else 0}):
                cases.append({'bytes': list(source), 'pattern': pattern, 'start': start, 'buffer_search': True})
for value in range(128):
    source = bytes([0xc0 | (value >> 6), 0x80 | (value & 63)]) + b'B'
    cases.append({'bytes': list(source), 'pattern': r'\<B', 'start': 2, 'buffer_search': True})
for value in range(128):
    pair = bytes([0xc0 | (value >> 6), 0x80 | (value & 63)])
    for width in [980, 981, 982, 983, 984, 985, 1023, 1024, 1025, 1967]:
        source = b'A' * width + pair + '\u0301'.encode() + b'B' * 2000
        for pattern, start in [('.', width), ('A.B', width-1), (r'.\@=.', width)]:
            cases.append({'bytes': list(source), 'pattern': pattern, 'start': start})
for value in range(128):
    source = b'A' + bytes([0xc0 | (value >> 6), 0x80 | (value & 63)]) + b'B'
    for pattern in [r'A@B\c', r'AAB\c', r'A.B\c', r'AB\c']:
        for start in [0, 1]:
            cases.append({'bytes': list(source), 'pattern': pattern, 'start': start})
with tempfile.TemporaryDirectory(prefix='rust-vim-overlong-regex-') as directory:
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
 execute 'edit! '.index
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
 call add(out,{'error':!empty(v:errmsg),'range':m[1]<0?v:null:m[1:2],'bytes':Bytes(m[0])})
 bwipeout!
endfor
call writefile([json_encode(out)],'native.json')
qa!
''')
    subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe.vim'],cwd=root,check=True)
    native = json.loads((root / 'native.json').read_text())
    rust = json.loads(subprocess.check_output(['target/debug/examples/byte-regex-driver', str(root / 'cases.json')],text=True))
assert len(cases) == len(native) == len(rust) == 24192
observations = [{'case': i, 'input': case, 'native': reference, 'rust': actual}
                for i,(case,reference,actual) in enumerate(zip(cases,native,rust))]
# 数値文字は既存のdocs/regex-coverage.mdの%構文方針により明示拒否する。
for item in observations:
    item['rejected'] = item['input']['pattern'] == r'\%d10'
failures = [case for case in observations if
            (case['rust'] != {'error': True} if case['rejected'] else case['native'] != case['rust'])]
Path('target/overlong-regex-differential.json').write_text(json.dumps({'vim_version':version,'vim_executable':vim,
    'observed':len(cases),'observations':observations,'failures':failures},ensure_ascii=False))
assert not failures, failures[:3]
print(f'Overlong regex: {sum(not c["rejected"] and not c["input"].get("buffer_search", False) for c in observations)} ranges/physical capture bytes; '
      f'{sum(not c["rejected"] and c["input"].get("buffer_search", False) for c in observations)} buffer start positions matched; '
      f'{sum(c["rejected"] for c in observations)} explicit rejections')
