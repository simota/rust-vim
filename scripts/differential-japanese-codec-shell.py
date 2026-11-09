#!/usr/bin/env python3
"""Named Japanese codecのshell read/write・++edit・tempfile/pipeを1080条件で比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
names=[]
for prefix,name in itertools.product(['','8bit-','2byte-'],['sjis','shift-jis','pck','ms932','windows-31j']):
 value=prefix+name;names.extend([value,value.upper().replace('-','_')])
read_data=[b'\\~\r\n',b'\x81\x60\x81\x91\n',b'\xf0\x40\xed\x40'];write_data=['\ufeffA¥‾〜¢£¬\r\n'.encode(),'A\ue000～∥\n'.encode(),'A😀B'.encode()];cases=[]
for name,binary,temporary,verb in itertools.product(names,[False,True],[False,True],['read','write']):
 for data in (read_data if verb=='read' else write_data):
  for read_edit in ([False,True] if verb=='read' else [False]):cases.append((name,list(data),binary,temporary,verb,read_edit))
assert len(cases)==1080
rows=[];failures=[]
with tempfile.TemporaryDirectory(prefix='rv-japanese-shell-') as d:
 root=Path(d);(root/'inputs').mkdir();(root/'got').mkdir();(root/'saved').mkdir();(root/'cases').write_text(json.dumps(cases))
 control=b'\xef\xbb\xbfbase\r\nlast\r\n'
 for n,(_,data,_,_,verb,_) in enumerate(cases):
  folder=root/'inputs'/str(n);folder.mkdir();(folder/'body').write_bytes(bytes(data));(folder/'current').write_bytes(control if verb=='read' else bytes(data))
 (root/'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup shell=/bin/sh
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
 silent! execute 'edit! inputs/'.n.'/current'
 call cursor(1,1)
 execute 'setlocal '.(c[2] ? 'nobin' : 'bin')
 execute 'set '.(c[3] ? 'stmp' : 'nostmp')
 let row={'input':c,'before':Options()}
 let v:errmsg=''
 silent! execute c[4].' ++enc='.c[0].' ++'.(c[2] ? 'bin' : 'nobin').(c[5] ? ' ++edit' : '').' !cat '.(c[4]=='read' ? 'inputs/'.n.'/body' : '>got/'.n)
 let row.error=v:errmsg
 let row.after=Options()
 let row.points=map(getline(1,'$'),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")')
 let v:errmsg=''
 silent! execute 'write! ++enc=utf-8 saved/'.n
 let row.write_error=v:errmsg
 call add(rows,row)
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
 subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=180);refs=json.loads((root/'result').read_text());assert len(refs)==1080;program=root/'program'
 for n,ref in enumerate(refs):
  name,data,binary,temporary,verb,read_edit=ref['input'];current=root/'inputs'/str(n)/'current';body=root/'inputs'/str(n)/'body';saved=root/'saved'/str(n);got=root/'got'/str(n);native_saved=list(saved.read_bytes());native_child=list(got.read_bytes()) if got.exists() else None;saved.unlink();got.unlink(missing_ok=True)
  command=verb+' ++enc='+name+' ++'+('bin' if binary else 'nobin')+(' ++edit' if read_edit else '')+' !cat '+(str(body) if verb=='read' else '>'+str(got))
  program.write_text(json.dumps({'commands':['setlocal '+('nobin' if binary else 'bin'),'set shell=/bin/sh '+('stmp' if temporary else 'nostmp'),command,'write! ++enc=utf-8 '+str(saved)],'observe_native_codepoints':True,'observe_file_options':True,'observed_options':['bin']}));actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(current),str(program),'--commands'],text=True).splitlines()[-1]);points=[]
  for i,line in enumerate(ref['points']):
   if i:points.append(10)
   points.extend(line)
  rust_saved=list(saved.read_bytes()) if saved.exists() else None;rust_child=list(got.read_bytes()) if got.exists() else None;expected={k:ref['after'][k] for k in ['fenc','ff','eol','bomb']}
  match=actual['text']==points and actual['file_options']==expected and actual['options']['bin']['local']==ref['after']['bin'] and rust_saved==native_saved and rust_child==native_child and not ref['write_error'] and current.read_bytes()==(control if verb=='read' else bytes(data)) and body.read_bytes()==bytes(data)
  row={'native':ref,'rust':actual,'native_saved':native_saved,'rust_saved':rust_saved,'native_child':native_child,'rust_child':rust_child,'matched':match};rows.append(row)
  if not match:failures.append(row)
Path('/tmp/rust-vim-japanese-codec-shell.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False));print('Named Japanese codec shell',len(rows),'failures',len(failures));assert len(rows)==1080 and not failures
