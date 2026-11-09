#!/usr/bin/env python3
"""Named Japanese codec30表記のedit/read/++edit・binary・badを8640条件で比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
names=[]
for prefix,name in itertools.product(['','8bit-','2byte-'],['sjis','shift-jis','pck','ms932','windows-31j']):
 value=prefix+name;names.extend([value,value.upper().replace('-','_')])
assert len(names)==30
profiles=[b'\x5c\x7e\n',b'\x81\x5f\x81\x60\x81\x61\x81\x7c\x81\x91\x81\x92\x81\xca\n',b'\x80\xa0\xfd\xfe\xff\n',b'\xed\x40\xee\xef\xf0\x40\xfa\x40\n',b'\x81\xadA\n',b'\xef\xbb\xbfA\n',b'A\n',b'\x82\xa0\n',b'\x81',b'A\0B\n',b'\xeb',b'A\r\nB\r\n']
cases=[(name,list(data),binary,bad,verb) for name,data,binary,bad,verb in itertools.product(names,profiles,[False,True],[None,'keep','drop','X'],['edit','read','read-edit'])];assert len(cases)==8640
rows=[];failures=[]
with tempfile.TemporaryDirectory(prefix='rv-japanese-options-') as d:
 root=Path(d);(root/'saved').mkdir();(root/'inputs').mkdir();(root/'cases').write_text(json.dumps(cases));current=root/'current';current_bytes=b'\xef\xbb\xbfbase\r\nlast\r\n';current.write_bytes(current_bytes)
 for n,(_,data,*_) in enumerate(cases):
  folder=root/'inputs'/str(n);folder.mkdir();(folder/'body').write_bytes(bytes(data))
 (root/'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup
let rows=[]
let cases=json_decode(join(readfile('cases'),"\n"))
for n in range(len(cases))
 let c=cases[n]
 silent! %bwipeout!
 enew!
 silent! edit! current
 call cursor(1,1)
 let baseline={'ff':&ff,'fenc':&fenc,'eol':&eol,'bomb':&bomb,'points':map(getline(1,'$'),'str2list(v:val,1)'),'cursor':getpos('.')[1:2]}
 execute 'setlocal '.(c[2] ? 'nobin' : 'bin')
 let v:errmsg=''
 let command=(c[4]=='edit' ? 'edit!' : 'read').' ++enc='.c[0].' ++'.(c[2] ? 'bin' : 'nobin').(c[3] is v:null ? '' : ' ++bad='.c[3]).(c[4]=='read-edit' ? ' ++edit' : '').' inputs/'.n.'/body'
 silent! execute command
 let row={'input':c,'baseline':baseline,'error':v:errmsg,'points':map(getline(1,'$'),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")'),'fenc':&fenc,'ff':&ff,'eol':&eol,'bomb':&bomb,'bin':&bin}
 let v:errmsg=''
 silent! execute 'write! ++enc=utf-8 saved/'.n
 let row.write_error=v:errmsg
 call add(rows,row)
 bwipeout!
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
 subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=180);refs=json.loads((root/'result').read_text());assert len(refs)==8640;program=root/'program'
 for n,ref in enumerate(refs):
  name,data,binary,bad,verb=ref['input'];assert ref['baseline']=={'ff':'dos','fenc':'utf-8','eol':1,'bomb':1,'points':[[98,97,115,101],[108,97,115,116]],'cursor':[1,1]},ref['baseline'];source=root/'inputs'/str(n)/'body';saved=root/'saved'/str(n);native_saved=list(saved.read_bytes());saved.unlink()
  command=('edit!' if verb=='edit' else 'read')+' ++enc='+name+' ++'+('bin' if binary else 'nobin')+(' ++bad='+bad if bad is not None else '')+(' ++edit' if verb=='read-edit' else '')+' '+str(source)
  program.write_text(json.dumps({'commands':['setlocal '+('nobin' if binary else 'bin'),command,'write! ++enc=utf-8 '+str(saved)],'observe_native_codepoints':True,'observe_file_options':True,'observed_options':['bin']}));actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(current),str(program),'--commands'],text=True).splitlines()[-1]);points=[]
  for i,line in enumerate(ref['points']):
   if i:points.append(10)
   points.extend(line)
  rust_saved=list(saved.read_bytes()) if saved.exists() else None;expected={k:ref[k] for k in ['fenc','ff','eol','bomb']}
  match=actual['text']==points and actual['file_options']==expected and actual['options']['bin']['local']==ref['bin'] and rust_saved==native_saved and not ref['error'] and not ref['write_error'] and current.read_bytes()==current_bytes and source.read_bytes()==bytes(data)
  row={'native':ref,'rust':actual,'native_saved':native_saved,'rust_saved':rust_saved,'matched':match};rows.append(row)
  if not match:failures.append(row)
Path('/tmp/rust-vim-japanese-codec-options.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False));print('Named Japanese codec options',len(rows),'failures',len(failures));assert len(rows)==8640 and not failures
