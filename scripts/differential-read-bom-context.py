#!/usr/bin/env python3
"""既存bufferのbombと++editのBOM検出を228 file/shell/filter条件で比較する。"""
import hashlib,itertools,json,os,shutil,subprocess,tempfile
from pathlib import Path
from native_observation import read_native_json, run_with_idle_stdin
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
cases=[]
for initial_bom,data,encoding,binary,verb,read_edit in itertools.product([False,True],[b'\xef\xbb\xbfbody\n',b'\xef\xbb\xbf',b'body\n'],[None,'utf-8',''],[False,True],['file','tempfile','pipe'],[False,True]):cases.append((initial_bom,list(data),encoding,binary,verb,read_edit))
for initial_bom,data,binary in itertools.product([False,True],[b'\xef\xbb\xbfbody\n',b'\xef\xbb\xbf',b'body\n'],[False,True]):cases.append((initial_bom,list(data),None,binary,'filter',False))
assert len(cases)==228
rows=[];failures=[]
with tempfile.TemporaryDirectory(prefix='rv-read-bom-context-') as d:
 root=Path(d);(root/'saved').mkdir();(root/'cases').write_text(json.dumps(cases))
 for n,(initial_bom,data,*_) in enumerate(cases):
  (root/('initial'+str(n))).write_bytes((b'\xef\xbb\xbf' if initial_bom else b'')+b'base\n');(root/str(n)).write_bytes(bytes(data))
 (root/'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup shell=/bin/sh
function! Options()
 return {'fenc':&fenc,'ff':&ff,'eol':&eol,'bomb':&bomb,'bin':&bin}
endfunction
let rows=[]
let cases=json_decode(join(readfile('cases'),"\n"))
for n in range(len(cases))
 let c=cases[n]
 enew!
 silent! execute 'edit! initial'.n
 execute 'setlocal '.(c[3] ? 'bin' : 'nobin')
 execute 'set '.(c[4]=='pipe' ? 'nostmp' : 'stmp')
 let row={'input':c,'before':Options()}
 let opts=(c[2] is v:null ? '' : ' ++enc='.c[2]).(c[5] ? ' ++edit' : '')
 let command=c[4]=='filter' ? '%!cat '.n : 'read'.opts.(c[4]=='file' ? ' ' : ' !cat ').n
 let row.command=command
 let v:errmsg=''
 silent! execute command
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
 result=run_with_idle_stdin([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=120)
 refs=read_native_json(root/'result',result,'BOM context');assert len(refs)==228
 for n,ref in enumerate(refs):
  _,data,encoding,binary,verb,read_edit=ref['input'];current=root/('initial'+str(n));saved=root/'saved'/str(n);native_saved=list(saved.read_bytes());saved.unlink()
  opts=(' ++enc='+encoding if encoding is not None else '')+(' ++edit' if read_edit else '')
  command='%!cat '+str(root/str(n)) if verb=='filter' else 'read'+opts+(' ' if verb=='file' else ' !cat ')+str(root/str(n))
  program=root/'program';program.write_text(json.dumps({'commands':['set shell=/bin/sh '+('nostmp' if verb=='pipe' else 'stmp'),'setlocal '+('bin' if binary else 'nobin'),command,'write! ++enc=utf-8 '+str(saved)],'observe_native_codepoints':True,'observe_file_options':True,'observed_options':['bin']}));actual=json.loads(subprocess.check_output([os.environ.get('RV_EX_DRIVER','target/debug/examples/ex-driver'),str(current),str(program),'--commands'],text=True).splitlines()[-1]);points=[]
  for i,line in enumerate(ref['points']):
   if i:points.append(10)
   points.extend(line)
  rust_saved=list(saved.read_bytes()) if saved.exists() else None
  match=actual['text']==points and actual['file_options']=={k:ref['after'][k] for k in ['fenc','ff','eol','bomb']} and actual['options']['bin']['local']==ref['after']['bin'] and rust_saved==native_saved and not ref['error'] and not ref['write_error']
  row={'native':ref,'rust':actual,'native_saved':native_saved,'rust_saved':rust_saved,'matched':match};rows.append(row)
  if not match:failures.append(row)
Path('/tmp/rust-vim-read-bom-context.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False));print('Read BOM context',len(rows),'failures',len(failures));assert len(rows)==228 and not failures
