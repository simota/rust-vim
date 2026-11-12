#!/usr/bin/env python3
"""文字列optionの元byte・照会全文を固定Vimへ照合する。"""
import json,os,subprocess,tempfile
from pathlib import Path
names=['shell','shellcmdflag','shellquote','shellxquote','shellxescape']
formats=['unix','dos','mac']
values=[b'a'+bytes([byte])+b'b' for byte in range(1,256)]
points=set(range(0x80,0xa0))|{0xad,0x70e,0x70f,0x710,0x180a,0x180f,0x200a,0x2010,0x2029,0x202f,0x205f,0x2070,0xfefe,0xff00,0xfff8,0xfffc,0xfffd,0x10000,0x1fffe}
for lo,hi in [(0x180b,0x180e),(0x200b,0x200f),(0x202a,0x202e),(0x2060,0x206f),(0xfff9,0xfffb),(0xfffe,0xffff)]:points.update(range(lo,hi+1))
points.add(0xfeff)
values += [('a'+chr(point)+'b').encode() for point in sorted(points)]
values += [text.encode() for text in ['', 'plain text', '日本界', '\u0301', '\u0301a', 'a\u0301', '\ufe0f', '界\u0301', '\u0301\u0301a']]
values += [b'\xc0\x80',b'\xe0\x80\x80',b'\xed\xa0\x80',b'\xf4\x90\x80\x80',b'\xc2',b'\xe3\x81','日本'.encode()+b'\xff'+b'end']
values += [b'a\xf4\x90\x80\x80b',b'\xc1\x81',b'\xf8\x88\x80\x80\x80',b'\xfc\x84\x80\x80\x80\x80',b'a\xf8\x88\x80\x80\x80b',b'a\xfc\x84\x80\x80\x80\x80b',b'\xfc\x80\x84\x90\x80\x80',b'\xf8\x80\x80\x81\x81']
values += ['\u180bx'.encode()]
cases=[{'value':list(value),'format':ff,'name':'shellcmdflag','query':'set shcf?'} for ff in formats for value in [b'a\x01b',b'a\tb',b'a\nb',b'a\rb',b'a\x7fb',b'a\xffb']]
for ff in formats:
 for name in names:
  for value in values:
   case={'value':list(value),'format':ff,'name':name,'query':'set '+name+'?'}
   if case not in cases:cases.append(case)
output=Path(os.environ.get('RV_OPTION_STRING_DISPLAY_OBSERVATIONS','target/option-string-display.json'));output.parent.mkdir(parents=True,exist_ok=True)
rows=[]
with tempfile.TemporaryDirectory(prefix='rv-option-string-display-') as directory:
 root=Path(directory);script=['let result=[]']
 for case in cases:
  value='"'+''.join('\\x%02x'%byte for byte in case['value'])+'"';name=case['name']
  script += ['set ff='+case['format'],'let &'+name+'='+value,"let v:errmsg=''",'redir => captured','silent '+case['query'],'redir END',"call add(result,[map(range(strlen(&"+name+")), 'char2nr(strpart(&"+name+",v:val,1))'), v:errmsg != '', map(range(strlen(captured)), 'char2nr(strpart(captured,v:val,1))')])"]
 script += ["call writefile([json_encode(result)],'native.json')",'qa!'];source='\n'.join(script)+'\n';(root/'commands.vim').write_text(source)
 output.with_suffix('.vim').write_text(source)
 run=subprocess.run(['vim','-Nu','NONE','-N','-n','-i','NONE','-es','-S','commands.vim'],cwd=root,capture_output=True,timeout=60);assert run.returncode==0,run.stderr
 native_raw=(root/'native.json').read_bytes();output.with_suffix('.native.json').write_bytes(native_raw);native=json.loads(native_raw);assert len(native)==len(cases)
 try:
  for index,(case,expected) in enumerate(zip(cases,native)):
   while expected[2] and expected[2][0]==10:expected[2].pop(0)
   while expected[2] and expected[2][-1]==10:expected[2].pop()
   expected[2]=expected[2] or None
   run=subprocess.run(['target/debug/examples/shell-option-driver',case['query'],case['name'],json.dumps([case['value'],case['format']])],capture_output=True,text=True,timeout=10);assert run.returncode==0,(index,run.stderr)
   actual=json.loads(run.stdout)
   actual[2]=list(actual[2].encode()) if isinstance(actual[2],str) else actual[2]
   rows.append({'case':index,'input':case,'native':expected,'rust':actual,'native_exit':0,'rust_exit':run.returncode,'differences':[] if expected==actual else ['state']})
   if (index+1)%100==0:output.write_text(json.dumps(rows));print('option string',index+1,len(cases),'differences',sum(bool(row['differences']) for row in rows),flush=True)
 finally:output.write_text(json.dumps(rows))
assert len(rows)==len(cases) and not any(row['differences'] for row in rows),[(row['case'],row['input'],row['native'],row['rust']) for row in rows if row['differences']]
print('Option string display:',len(rows),'complete byte/query/error states matched Vim 8.2',flush=True)
