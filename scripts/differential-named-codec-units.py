#!/usr/bin/env python3
"""追加Unicode/状態付きcodec/利用不能名の全1/2byteを固定Vimへ比較する。"""
import json,shutil,subprocess,tempfile
from pathlib import Path
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[[first] for first in range(256)]+[[first,second] for first in range(256) for second in range(256)]
encodings={name:'Named('+json.dumps(name)+')' for name in ['utf-16','utf-16le','ucs-2','ucs-2le','ucs-4','ucs-4le','koi8-r','utf-7','iso-2022-jp','not-a-codec','ucs-bom']};encodings.update({'':'Internal','utf-8':'Utf8'});formats={'unix':'Unix','dos':'Dos','mac':'Mac'};observations=[];failures=[];output=Path('/tmp/rust-vim-named-codec-units.json')
with tempfile.TemporaryDirectory(prefix='rust-vim-forced-codec-') as d:
 root=Path(d)
 for i,case in enumerate(cases):(root/str(i)).write_bytes(bytes(case))
 (root/'inputs.json').write_text(json.dumps(cases))
 for encoding in list(encodings)[:-2]:
  script='set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol\n'+r"""
function! Bytes(text)
 let result=[]
 if !empty(a:text)
  for at in range(0,strlen(a:text)-1)
   call add(result,char2nr(strpart(a:text,at,1),1))
  endfor
 endif
 return result
endfunction
let out=[]
for index in range(0,65791)
 execute 'edit! ++enc=ENCODING ' . index
 let rows=getline(1,'$')
 call add(out,{'lines':map(copy(rows),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")'),'bytes':map(copy(rows),'Bytes(v:val)'),'encoding':&fenc,'format':&ff,'endofline':&eol,'bom':&bomb,'readonly':&readonly})
 bwipeout!
endfor
call writefile([json_encode(out)],'native.json')
qa!
""".replace('ENCODING',encoding)
  (root/'probe').write_text(script);proc=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=120);assert proc.returncode==0,proc.stderr
  native=json.loads((root/'native.json').read_text());proc=subprocess.run(['target/debug/examples/codec-driver',str(root/'inputs.json'),'--encoding',encoding,'--native-codepoints'],capture_output=True,text=True,timeout=120);assert proc.returncode==0,proc.stderr;rust=json.loads(proc.stdout);assert len(native)==len(rust)==len(cases)==65792
  for i,(reference,actual) in enumerate(zip(native,rust)):
   raw=b'\n'.join(bytes(0 if byte==10 else byte for byte in line) for line in reference['bytes'])
   expected={'text':[point for n,line in enumerate(reference['lines']) for point in ([10] if n else [])+line],'bytes':list(raw),'encoding':encodings[reference['encoding']],'format':formats[reference['format']],'endofline':bool(reference['endofline']),'bom':bool(reference['bom'])}
   row={'encoding':encoding,'case':i,'input':cases[i],'expected':expected,'rust':actual,'native_readonly':reference['readonly']};observations.append(row)
   if actual!=expected:failures.append(row)
  output.write_text(json.dumps({'observed':len(observations),'observations':observations,'failures':failures},ensure_ascii=False));print(encoding,'65792 observed, total failures',len(failures),flush=True)
assert len(observations)==723712 and not failures,len(failures)
print('Named codecs: 723712 full decoding results matched Vim 8.2')
