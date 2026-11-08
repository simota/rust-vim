#!/usr/bin/env python3
"""DOSの独立Ctrl-Z EOFとcodec/binary/Unix/Macの3168条件を比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995';rows=[];failures=[]
original=[(list(body),encoding,flag,ff,verb,None) for body,encoding,flag,ff,verb in itertools.product([b'A\r\n\x1a',b'\x1a',b'A\x1a'],['utf-8','cp932','euc-jp','latin1'],[None,'bin','nobin'],['dos','unix'],['edit','read'])]
cases=list(original);seen={json.dumps(c) for c in cases}
data=[b'A\r\n\x1a',b'\x1a',b'A\x1a',b'\r\n\x1a',b'\xef\xbb\xbf\x1a',b'\x80\r\n\x1a',b'A\n\x1a\n',b'\xef\xbb\xbf\xef\xbb\xbf\x1a',b'\0\x1a',b'\xc0\x9a',b'A\r\n\xc0\x9a']
for body,encoding,flag,ff,verb,bad in itertools.product(data,[None,'','utf-8','cp932','euc-jp','latin1'],[None,'bin','nobin'],[None,'dos','unix','mac'],['edit','read'],[None,'keep']):
 c=(list(body),encoding,flag,ff,verb,bad);key=json.dumps(c)
 if key not in seen:cases.append(c);seen.add(key)
assert len(original)==144 and len(cases)==3168

with tempfile.TemporaryDirectory(prefix='rv-next-dos-eof-') as d:
 p=Path(d);(p/'saved').mkdir();(p/'cases').write_text(json.dumps(cases))
 for n,(body,*_) in enumerate(cases):(p/str(n)).write_bytes(bytes(body))
 (p/'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup
let cases=json_decode(join(readfile('cases'),"\n"))
let rows=[]
for n in range(len(cases))
 enew!
 setlocal nobin fenc=utf-8 ff=unix eol nobomb
 call setline(1,'base')
 let c=cases[n]
 let v:errmsg=''
 silent! execute c[4].(c[4]=='edit' ? '!' : '').(c[1] is v:null ? '' : ' ++enc='.c[1]).(c[2] is v:null ? '' : ' ++'.c[2]).(c[3] is v:null ? '' : ' ++ff='.c[3]).(c[5] is v:null ? '' : ' ++bad='.c[5]).' '.n
 let row={'input':c,'error':v:errmsg,'points':map(getline(1,'$'),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")'),'options':{'fenc':&fenc,'ff':&ff,'eol':&eol,'bomb':&bomb},'binary':&bin}
 silent! execute 'write! ++enc=utf-8 saved/'.n
 call add(rows,row)
 bwipeout!
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
 proc=subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=p,capture_output=True,timeout=60);refs=json.loads((p/'result').read_text());assert len(refs)==3168
 current=p/'current'
 for n,ref in enumerate(refs):
  body,encoding,flag,ff,verb,bad=ref['input'];current.write_bytes(b'base\n');saved=p/'saved'/str(n);native_saved=list(saved.read_bytes());saved.unlink();cmd=verb+('!' if verb=='edit' else '')+(' ++enc='+encoding if encoding is not None else '')+(' ++'+flag if flag else '')+(' ++ff='+ff if ff else '')+(' ++bad='+bad if bad else '')+' '+str(p/str(n));program=p/'program';program.write_text(json.dumps({'commands':[cmd,'write! ++enc=utf-8 '+str(saved)],'observe_file_options':True,'observe_native_codepoints':True,'observed_options':['bin']}));actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(current),str(program),'--commands'],text=True).splitlines()[-1]);points=[]
  for i,line in enumerate(ref['points']):
   if i:points.append(10)
   points.extend(line)
  got=list(saved.read_bytes());match=actual['text']==points and actual['file_options']==ref['options'] and actual['options']['bin']['local']==ref['binary'] and got==native_saved;row={'native':ref,'native_saved':native_saved,'rust':actual,'rust_saved':got,'matched':match};rows.append(row)
  if not match:failures.append(row)
Path('/tmp/rust-vim-dos-eof.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False));print('DOS EOF',len(rows),'failures',len(failures));assert len(rows)==3168 and not failures
