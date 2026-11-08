#!/usr/bin/env python3
"""codec別名101表記の一時write設定と保存byteを3030条件で比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
from codec_alias_cases import ALIASES
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
data=['A§B\n'.encode(),'\ufeffA§B\r\n'.encode(),'A§B'.encode(),b'A\0B\n',b'']
cases=[(alias,list(body),binary,ff) for alias,body,binary,ff in itertools.product(ALIASES,data,[False,True],[None,'dos','mac'])];assert len(cases)==3030
rows=[];failures=[]
with tempfile.TemporaryDirectory(prefix='rv-codec-alias-write-') as d:
 root=Path(d);(root/'saved').mkdir();(root/'cases').write_text(json.dumps(cases))
 for n,(_,body,_,_) in enumerate(cases):(root/str(n)).write_bytes(bytes(body))
 (root/'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup
function! Options()
 return {'fenc':&fenc,'ff':&ff,'eol':&eol,'bomb':&bomb,'bin':&bin}
endfunction
let rows=[]
let cases=json_decode(join(readfile('cases'),"\n"))
for n in range(len(cases))
 let c=cases[n]
 enew!
 silent! execute 'edit! '.n
 execute 'setlocal '.(c[2] ? 'bin' : 'nobin')
 let row={'input':c,'before':Options(),'points':map(getline(1,'$'),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")')}
 let v:errmsg=''
 silent! execute 'write! ++enc='.c[0].(c[3] is v:null ? '' : ' ++ff='.c[3]).' saved/'.n
 let row.error=v:errmsg
 let row.after=Options()
 call add(rows,row)
 bwipeout!
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
 proc=subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=120);refs=json.loads((root/'result').read_text());assert len(refs)==3030
 current=root/'current';program=root/'program'
 def run(commands):
  program.write_text(json.dumps({'commands':commands,'observe_file_options':True,'observe_native_codepoints':True,'observed_options':['bin']}))
  return json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(current),str(program),'--commands'],text=True).splitlines()[-1])
 for n,ref in enumerate(refs):
  alias,body,binary,ff=ref['input'];current.write_bytes(bytes(body));saved=root/'saved'/str(n);native_saved=list(saved.read_bytes()) if saved.exists() else None;saved.unlink(missing_ok=True);setup=['setlocal '+('bin' if binary else 'nobin')];pre=run(setup);points=[]
  for i,line in enumerate(ref['points']):
   if i:points.append(10)
   points.extend(line)
  expected={k:ref['before'][k] for k in ['fenc','ff','eol','bomb']};parity=pre['text']==points and pre['file_options']==expected and pre['options']['bin']['local']==ref['before']['bin']
  actual=run(setup+['write! ++enc='+alias+(' ++ff='+ff if ff else '')+' '+str(saved)]);got=list(saved.read_bytes()) if saved.exists() else None
  match=parity and actual['text']==points and actual['file_options']==expected and actual['options']['bin']['local']==ref['after']['bin'] and ref['before']==ref['after'] and got==native_saved and not ref['error'] and current.read_bytes()==bytes(body)
  row={'native':ref,'native_saved':native_saved,'before_rust':pre,'state_parity':parity,'rust':actual,'rust_saved':got,'matched':match};rows.append(row)
  if not match:failures.append(row)
Path('/tmp/rust-vim-codec-alias-write.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False));print('Codec alias write',len(rows),'failures',len(failures));assert len(rows)==3030 and not failures
