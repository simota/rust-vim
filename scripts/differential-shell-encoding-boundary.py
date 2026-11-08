#!/usr/bin/env python3
"""Latin1 shell入力のUTF8未完suffixと8192byte境界を864条件で比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
units=[b'\xc0\x80',b'\xe3\x81\x82',b'\xf0\x9f\x98\x80',b'\xf8\x88\x80\x80\x80',b'\xfc\x84\x80\x80\x80\x80',b'\xff',b'\xe3\x81',b'\xfc\x84\x80']
cases=[(size,list(unit),eol,ff,binary) for size,unit,eol,ff,binary in itertools.product([0,1,8190,8191,8192,8193,16382,16383,16384],units,[False,True],['unix','dos','mac'],[False,True])];assert len(cases)==864
rows=[];failures=[]
with tempfile.TemporaryDirectory(prefix='rv-latin1-boundary-') as d:
 root=Path(d);(root/'got').mkdir();(root/'cases').write_text(json.dumps(cases))
 for n,(size,unit,eol,_,_) in enumerate(cases):(root/str(n)).write_bytes(b'A'*size+bytes(unit)+(b'\n' if eol else b''))
 (root/'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 nofixeol nofsync nobackup nowritebackup shell=/bin/sh stmp
let rows=[]
let cases=json_decode(join(readfile('cases'),"\n"))
for n in range(len(cases))
 let c=cases[n]
 enew!
 silent! execute 'edit! ++enc=utf-8 ++bad=keep '.n
 execute 'setlocal '.(c[4] ? 'bin' : 'nobin')
 let v:errmsg=''
 silent! execute 'write ++enc=latin1 ++ff='.c[3].' !cat >got/'.n
 call add(rows,{'input':c,'error':v:errmsg,'fenc':&fenc,'ff':&ff,'eol':&eol,'bomb':&bomb,'bin':&bin})
 bwipeout!
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
 subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=180);refs=json.loads((root/'result').read_text());assert len(refs)==864
 current=root/'current';current.write_bytes(b'base\n');program=root/'program';saved=root/'saved'
 for n,ref in enumerate(refs):
  size,unit,eol,ff,binary=ref['input'];source=root/str(n);body=b'A'*size+bytes(unit)+(b'\n' if eol else b'');got=root/'got'/str(n);native=got.read_bytes();got.unlink();saved.unlink(missing_ok=True)
  commands=['edit! ++enc=utf-8 ++bad=keep '+str(source),'setlocal '+('bin' if binary else 'nobin'),'set shell=/bin/sh stmp','write ++enc=latin1 ++ff='+ff+' !cat >'+str(got),'write! ++enc=utf-8 '+str(saved)]
  program.write_text(json.dumps({'commands':commands,'observe_file_options':True,'observed_options':['bin']}));actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(current),str(program),'--commands'],text=True).splitlines()[-1]);rust=got.read_bytes() if got.exists() else None
  expected_options={k:ref[k] for k in ['fenc','ff','eol','bomb']};match=rust==native and not ref['error'] and actual['file_options']==expected_options and actual['options']['bin']['local']==ref['bin'] and source.read_bytes()==body and saved.read_bytes()==body and current.read_bytes()==b'base\n'
  row={'native':ref,'native_len':len(native),'native_sha256':hashlib.sha256(native).hexdigest(),'rust_len':len(rust) if rust is not None else None,'rust_sha256':hashlib.sha256(rust).hexdigest() if rust is not None else None,'rust_options':actual['file_options'],'matched':match};rows.append(row)
  if not match:row.update(native_tail=list(native[-32:]),rust_tail=list(rust[-32:]) if rust is not None else None);failures.append(row)
Path('/tmp/rust-vim-shell-encoding-boundary.json').write_text(json.dumps({'observed':len(rows),'observations':rows,'failures':failures,'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest()}));print('Real Ex Latin1 boundary',len(rows),'failures',len(failures));assert len(rows)==864 and not failures
