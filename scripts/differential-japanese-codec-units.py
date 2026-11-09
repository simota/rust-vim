#!/usr/bin/env python3
"""SJIS/MS932/Windows-31Jの全1/2byte入力をNativeの本文・原byte・metadataへ比較する。"""
import json,shutil,subprocess,tempfile
from pathlib import Path
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[[first] for first in range(256)]+[[first,second] for first in range(256) for second in range(256)]
encodings={'sjis':'Sjis','ms932':'Ms932(None)','windows-31j':'Windows31j(None)'};formats={'unix':'Unix','dos':'Dos','mac':'Mac'};observations=[];failures=[];output=Path('/tmp/rust-vim-japanese-codec-units.json')
with tempfile.TemporaryDirectory(prefix='rust-vim-forced-codec-') as d:
 root=Path(d)
 for i,case in enumerate(cases):(root/str(i)).write_bytes(bytes(case))
 (root/'inputs.json').write_text(json.dumps(cases))
 for encoding in encodings:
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
 call add(out,{'lines':rows,'bytes':map(copy(rows),'Bytes(v:val)'),'encoding':&fenc,'format':&ff,'endofline':&eol,'bom':&bomb,'readonly':&readonly})
 bwipeout!
endfor
call writefile([json_encode(out)],'native.json')
qa!
""".replace('ENCODING',encoding)
  (root/'probe').write_text(script);proc=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=120);assert proc.returncode==0,proc.stderr
  native=json.loads((root/'native.json').read_text());proc=subprocess.run(['target/debug/examples/codec-driver',str(root/'inputs.json'),'--encoding',encoding],capture_output=True,text=True,timeout=120);assert proc.returncode==0,proc.stderr;rust=json.loads(proc.stdout);assert len(native)==len(rust)==len(cases)==65792
  for i,(reference,actual) in enumerate(zip(native,rust)):
   raw=b'\n'.join(bytes(0 if byte==10 else byte for byte in line) for line in reference['bytes'])
   expected={'text':'\n'.join(line.replace('\n','\0') for line in reference['lines']),'bytes':list(raw),'encoding':encodings[reference['encoding']],'format':formats[reference['format']],'endofline':bool(reference['endofline']),'bom':bool(reference['bom'])}
   row={'encoding':encoding,'case':i,'input':cases[i],'expected':expected,'rust':actual,'native_readonly':reference['readonly']};observations.append(row)
   if actual!=expected:failures.append(row)
  output.write_text(json.dumps({'observed':len(observations),'observations':observations,'failures':failures},ensure_ascii=False));print(encoding,'65792 observed, total failures',len(failures),flush=True)
assert len(observations)==197376 and not failures,len(failures)
print('Named Japanese codecs: 197376 full decoding results matched Vim 8.2')
