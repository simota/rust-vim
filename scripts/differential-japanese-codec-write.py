#!/usr/bin/env python3
"""Named encodingの実Ex保存、一時設定、表現不可時の既存target保持を2160条件で比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
names=[]
for prefix,name in itertools.product(['','8bit-','2byte-'],['sjis','shift-jis','pck','ms932','windows-31j']):
 value=prefix+name;names.extend([value,value.upper().replace('-','_')])
profiles=['A¥‾＼〜‖−¢£¬B\n'.encode(),'A～∥－￠￡￢B\r\n'.encode(),'A😀B'.encode(),b'\xef\xbb\xbfA\\~\n',b'',b'A\0B\n']
cases=[(name,list(body),binary,ff,force) for name,body,binary,ff,force in itertools.product(names,profiles,[False,True],[None,'dos','mac'],[False,True])];assert len(cases)==2160
rows=[];failures=[]
with tempfile.TemporaryDirectory(prefix='rv-japanese-write-') as d:
 root=Path(d);(root/'inputs').mkdir();(root/'outputs').mkdir();(root/'cases').write_text(json.dumps(cases))
 for n,(_,body,_,_,force) in enumerate(cases):
  folder=root/'inputs'/str(n);folder.mkdir();(folder/'body').write_bytes(bytes(body))
  if force:(root/'outputs'/str(n)).write_bytes(b'sentinel')
 (root/'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup
function! Options()
 return {'fenc':&fenc,'ff':&ff,'eol':&eol,'bomb':&bomb,'bin':&bin}
endfunction
let rows=[]
let cases=json_decode(join(readfile('cases'),"\n"))
for n in range(len(cases))
 silent! %bwipeout!
 enew!
 set nobin
 let c=cases[n]
 silent! execute 'edit! inputs/'.n.'/body'
 execute 'setlocal '.(c[2] ? 'nobin' : 'bin')
 let row={'input':c,'before':Options(),'points':map(getline(1,'$'),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")')}
 let v:errmsg=''
 silent! execute 'write'.(c[4] ? '!' : '').' ++enc='.c[0].' ++'.(c[2] ? 'bin' : 'nobin').(c[3] is v:null ? '' : ' ++ff='.c[3]).' outputs/'.n
 let row.error=v:errmsg
 let row.after=Options()
 call add(rows,row)
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
 subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=180);refs=json.loads((root/'result').read_text());assert len(refs)==2160;program=root/'program'
 for n,ref in enumerate(refs):
  name,body,binary,ff,force=ref['input'];current=root/'inputs'/str(n)/'body';saved=root/'outputs'/str(n);native_saved=list(saved.read_bytes()) if saved.exists() else None
  if force:saved.write_bytes(b'sentinel')
  else:saved.unlink(missing_ok=True)
  command='write'+('!' if force else '')+' ++enc='+name+' ++'+('bin' if binary else 'nobin')+(' ++ff='+ff if ff else '')+' '+str(saved)
  program.write_text(json.dumps({'commands':['setlocal '+('nobin' if binary else 'bin'),command],'observe_native_codepoints':True,'observe_file_options':True,'observed_options':['bin']}));actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(current),str(program),'--commands'],text=True).splitlines()[-1]);points=[]
  for i,line in enumerate(ref['points']):
   if i:points.append(10)
   points.extend(line)
  rust_saved=list(saved.read_bytes()) if saved.exists() else None;expected={k:ref['after'][k] for k in ['fenc','ff','eol','bomb']}
  match=ref['before']==ref['after'] and actual['text']==points and actual['file_options']==expected and actual['options']['bin']['local']==ref['after']['bin'] and rust_saved==native_saved and current.read_bytes()==bytes(body)
  row={'native':ref,'rust':actual,'native_saved':native_saved,'rust_saved':rust_saved,'matched':match};rows.append(row)
  if not match:failures.append(row)
Path('/tmp/rust-vim-japanese-codec-write.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False));print('Named Japanese codec writes',len(rows),'failures',len(failures));assert len(rows)==2160 and not failures
