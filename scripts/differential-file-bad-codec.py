#!/usr/bin/env python3
"""++badの候補選択・強制復号・警告・実保存byteを固定Vimと比較する。"""
import hashlib,json,shutil,subprocess,tempfile
from pathlib import Path

vim=shutil.which('vim')
version=subprocess.check_output([vim,'--version'],text=True)
assert version.splitlines()[1]=='Included patches: 1-3995',version
encodings={None:None,'utf-8':'Utf8','cp932':'Cp932','euc-jp':'EucJp','latin1':'Latin1'}
base=[b'A\x80B',b'A\xe0\x81\x81B',b'A\xc0\x80B',b'\xef\xbb\xbfA\x80B',b'A\xfc\x80\x80\x80\x81\x81B',b'\x82',b'\x82 B',b'\xa1',b'\x8f\xa1',b'\xff\xfeA',b'A\xe6\x97',b'\0A\r\n','日本語?'.encode(),b'\xef\xbb\xbf',b'']
cases=base+[bytes([n]) for n in range(256)]+[b'A'+bytes([n])+b'B' for n in range(256)]
for lead in [0xc0,0xdf,0xe0,0xed,0xf4,0xf8,0xfc,0xfd]:
 for following in [0,10,13,32,65,0x7f,0x80,0x8e,0x8f,0x9f,0xa0,0xbf,0xc0,0xe0,0xfe,0xff]:
  cases.append(b'A'+bytes([lead,following])+b'B')
for width,lead in [(3,0xe0),(3,0xed),(4,0xf4),(5,0xf8),(6,0xfc)]:
 for suffix in [0x80,0x81,0xbf]:cases.append(b'A'+bytes([lead])+bytes([suffix])*(width-1)+b'B')
assert len(cases)==670
rows=[];failures=[];output=Path('/tmp/rust-vim-file-bad-codec.json')
with tempfile.TemporaryDirectory(prefix='rust-vim-file-bad-codec-') as d:
 root=Path(d);(root/'saved').mkdir()
 for i,data in enumerate(cases):(root/str(i)).write_bytes(data)
 (root/'inputs').write_text(json.dumps([list(data) for data in cases]))
 for encoding in encodings:
  for bad in [None,'?','X','keep','drop']:
   option=' ++ff=unix'+(' ++enc='+encoding if encoding else '')+(' ++bad='+bad if bad else '')
   (root/'probe').write_text('''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 nofixeol nofsync nobackup nowritebackup
function! Bytes(text)
 let out=[]
 if !empty(a:text)
  for at in range(strlen(a:text))
   let byte=char2nr(strpart(a:text,at,1),1)
   call add(out,byte==10 ? 0 : byte)
  endfor
 endif
 return out
endfunction
let out=[]
for index in range(COUNT)
 enew!
 let v:errmsg=''
 silent! execute 'edit!OPTIONS '.index
 let row={'error':v:errmsg,'points':map(getline(1,'$'),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")'),'bytes':map(getline(1,'$'),'Bytes(v:val)'),'encoding':&fenc,'format':&ff,'endofline':&eol,'bom':&bomb,'warning':&ro}
 let v:errmsg=''
 silent! execute 'write! saved/'.index
 let row.write_error=v:errmsg
 call add(out,row)
 bwipeout!
endfor
call writefile([json_encode(out)],'native')
qa!
'''.replace('COUNT',str(len(cases))).replace('OPTIONS',option))
   proc=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=120)
   assert proc.returncode==0,(encoding,bad,proc.stderr)
   native=json.loads((root/'native').read_text())
   command=['target/debug/examples/codec-driver',str(root/'inputs'),'--format','unix','--loaded','--roundtrip','--read-state','--native-codepoints']+(['--encoding',encoding] if encoding else [])+(['--bad',bad] if bad else [])
   rust=json.loads(subprocess.check_output(command,text=True,timeout=120))
   assert len(native)==len(rust)==len(cases)
   for i,(reference,actual) in enumerate(zip(native,rust,strict=True)):
    saved=root/'saved'/str(i)
    reference['saved']=list(saved.read_bytes()) if saved.exists() else None
    saved.unlink(missing_ok=True)
    points=[];raw=[]
    for line,(p,b) in enumerate(zip(reference['points'],reference['bytes'],strict=True)):
     if line:points.append(10);raw.append(10)
     points.extend(p);raw.extend(b)
    expected={'text':points,'bytes':raw,'encoding':encodings[reference['encoding']],'format':'Unix','endofline':bool(reference['endofline']),'bom':bool(reference['bom']),'warning':bool(reference['warning']) or (reference['encoding']!='utf-8' and not reference['write_error'] and reference['saved']!=list(cases[i])),'encoded':None if reference['write_error'] else reference['saved']}
    observed={k:actual[k] for k in expected}
    row={'encoding':encoding,'bad':bad,'index':i,'input':list(cases[i]),'native':reference,'rust':actual,'expected':expected,'observed':observed}
    rows.append(row)
    if observed!=expected or reference['error'] or bool(reference['write_error'])!=(actual['encoded'] is None):failures.append(row)
   output.write_text(json.dumps({'reference':str(Path(vim).resolve()),'version':version,'sha256':hashlib.sha256(Path(vim).read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False))
   print(encoding,bad,'observed',len(rows),'failures',len(failures),flush=True)
assert len(rows)==16750 and not failures,len(failures)
print('Bad policy: 16750 decoding/metadata/save observations passed Native + documented roundtrip/safe-save rules')
