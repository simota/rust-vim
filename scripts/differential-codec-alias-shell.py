#!/usr/bin/env python3
"""別名101表記のshell read/write・++edit・tempfile/pipeを3636条件で比較する。"""
import hashlib,itertools,json,os,shutil,subprocess,tempfile
from pathlib import Path
from codec_alias_cases import ALIASES
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
data=['A§B\n'.encode(),'\ufeffA§B\r\n'.encode(),'A§B'.encode()]
cases=[]
for alias,body,binary,temporary,verb in itertools.product(ALIASES,data,[False,True],[False,True],['read','write']):
 for read_edit in ([False,True] if verb=='read' else [False]):cases.append((alias,list(body),binary,temporary,verb,read_edit))
assert len(cases)==3636
rows=[];failures=[]
with tempfile.TemporaryDirectory(prefix='rv-codec-alias-shell-') as d:
 root=Path(d);(root/'saved').mkdir();(root/'got').mkdir();(root/'cases').write_text(json.dumps(cases))
 for n,(_,body,*_) in enumerate(cases):(root/str(n)).write_bytes(bytes(body))
 (root/'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup shell=/bin/sh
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
 execute 'set '.(c[3] ? 'stmp' : 'nostmp')
 let row={'input':c,'before':Options()}
 let v:errmsg=''
 silent! execute c[4].' ++enc='.c[0].(c[5] ? ' ++edit' : '').' !cat '.(c[4]=='read' ? n : '>got/'.n)
 let row.error=v:errmsg
 let row.after=Options()
 let row.points=map(getline(1,'$'),'str2list(v:val,1)')
 let v:errmsg=''
 silent! execute 'write! ++enc=utf-8 saved/'.n
 let row.write_error=v:errmsg
 call add(rows,row)
 bwipeout!
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
 proc=subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=300);refs=json.loads((root/'result').read_text());assert len(refs)==3636
 current=root/'current';program=root/'program'
 for n,ref in enumerate(refs):
  alias,body,binary,temporary,verb,read_edit=ref['input'];current.write_bytes(bytes(body));saved=root/'saved'/str(n);got=root/'got'/str(n);native_saved=list(saved.read_bytes()) if saved.exists() else None;native_child=list(got.read_bytes()) if got.exists() else None;saved.unlink(missing_ok=True);got.unlink(missing_ok=True)
  command=verb+' ++enc='+alias+(' ++edit' if read_edit else '')+' !cat '+(str(root/str(n)) if verb=='read' else '>'+str(got))
  setup=['set shell=/bin/sh '+('stmp' if temporary else 'nostmp'),'setlocal '+('bin' if binary else 'nobin')]
  program.write_text(json.dumps({'commands':setup+[command,'write! ++enc=utf-8 '+str(saved)],'observe_native_codepoints':True,'observe_file_options':True,'observed_options':['bin']}));actual=json.loads(subprocess.check_output([os.environ.get('RV_EX_DRIVER','target/debug/examples/ex-driver'),str(current),str(program),'--commands'],text=True).splitlines()[-1]);points=[]
  for i,line in enumerate(ref['points']):
   if i:points.append(10)
   points.extend(line)
  rust_saved=list(saved.read_bytes()) if saved.exists() else None;rust_child=list(got.read_bytes()) if got.exists() else None;expected={k:ref['after'][k] for k in ['fenc','ff','eol','bomb']}
  match=actual['text']==points and actual['file_options']==expected and actual['options']['bin']['local']==ref['after']['bin'] and rust_saved==native_saved and rust_child==native_child and not ref['error'] and not ref['write_error'] and current.read_bytes()==bytes(body)
  row={'native':ref,'native_saved':native_saved,'native_child':native_child,'rust':actual,'rust_saved':rust_saved,'rust_child':rust_child,'matched':match};rows.append(row)
  if not match:failures.append(row)
Path('/tmp/rust-vim-codec-alias-shell.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False));print('Codec alias shell',len(rows),'failures',len(failures));assert len(rows)==3636 and not failures
