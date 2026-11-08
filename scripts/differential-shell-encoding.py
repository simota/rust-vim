#!/usr/bin/env python3
"""表現不可文字を含む4codecの実Ex shell入力を960条件で比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
profiles=[b'A\xf0\x9f\x98\x80B\n','日本\n'.encode(),b'A\xc0\x80B\n',b'A\xffB\n','A\u0080B\n'.encode(),'A\uffe0B\n'.encode(),'A\ue000B\n'.encode(),b'A\xf8\x88\x80\x80\x80B\n',b'A\xe3\x81',b'A\0B\n']
cases=[(list(data),enc,ff,binary,temporary,verb) for data,enc,ff,binary,temporary,verb in itertools.product(profiles,['utf-8','latin1','cp932','euc-jp'],['unix','dos','mac'],[False,True],[False,True],['write','filter'])];assert len(cases)==960
rows=[];failures=[]
with tempfile.TemporaryDirectory(prefix='rv-shell-encoding-') as d:
 root=Path(d);(root/'got').mkdir();(root/'saved').mkdir();(root/'cases').write_text(json.dumps(cases))
 for n,(data,enc,ff,*_) in enumerate(cases):
  (root/str(n)).write_bytes(bytes(data));(root/('init'+str(n))).write_bytes(b'base'+({'unix':b'\n','dos':b'\r\n','mac':b'\r'}[ff] if bytes(data).endswith(b'\n') else b''))
 (root/'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup shell=/bin/sh
function! Options()
 return {'fenc':&fenc,'ff':&ff,'eol':&eol,'bomb':&bomb,'bin':&bin}
endfunction
function! Points()
 return map(getline(1,'$'),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")')
endfunction
let rows=[]
let cases=json_decode(join(readfile('cases'),"\n"))
for n in range(len(cases))
 let c=cases[n]
 enew!
 if c[5]=='write'
  silent! execute 'edit! ++enc=utf-8 ++bad=keep '.n
 else
  silent! execute 'edit! ++enc='.c[1].' ++ff='.c[2].' init'.n
  silent! execute '0read ++enc=utf-8 ++bad=keep ++ff=unix '.n
  silent! $delete _
 endif
 execute 'setlocal '.(c[3] ? 'bin' : 'nobin')
 execute 'set '.(c[4] ? 'stmp' : 'nostmp')
 let row={'input':c,'before':Options(),'before_points':Points()}
 let v:errmsg=''
 if c[5]=='write'
  silent! execute 'write ++enc='.c[1].' ++ff='.c[2].' !cat >got/'.n
 else
  silent! execute '%!cat >got/'.n.'; printf kept'
 endif
 let row.error=v:errmsg
 let row.after=Options()
 let row.points=Points()
 let v:errmsg=''
 silent! execute 'write! ++enc=utf-8 saved/'.n
 let row.write_error=v:errmsg
 call add(rows,row)
 bwipeout!
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
 subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=180);refs=json.loads((root/'result').read_text());assert len(refs)==960
 current=root/'current';current.write_bytes(b'base\n');program=root/'program'
 def run(commands):
  program.write_text(json.dumps({'commands':commands,'observe_native_codepoints':True,'observe_file_options':True,'observed_options':['bin']}))
  return json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(current),str(program),'--commands'],text=True).splitlines()[-1])
 def points(lines):
  return [v for n,line in enumerate(lines) for v in ([10] if n else [])+line]
 for n,ref in enumerate(refs):
  data,enc,ff,binary,temporary,verb=ref['input'];body=root/str(n);initial=root/('init'+str(n));saved=root/'saved'/str(n);got=root/'got'/str(n);native_saved=list(saved.read_bytes());native_child=list(got.read_bytes()) if got.exists() else None;saved.unlink();got.unlink(missing_ok=True);original_init=initial.read_bytes()
  setup=['edit! ++enc=utf-8 ++bad=keep '+str(body)] if verb=='write' else ['edit! ++enc='+enc+' ++ff='+ff+' '+str(initial),'0read ++enc=utf-8 ++bad=keep ++ff=unix '+str(body),'$delete _']
  setup+=['setlocal '+('bin' if binary else 'nobin'),'set shell=/bin/sh '+('stmp' if temporary else 'nostmp')]
  before=run(setup);expected_before={k:ref['before'][k] for k in ['fenc','ff','eol','bomb']};parity=before['text']==points(ref['before_points']) and before['file_options']==expected_before and before['options']['bin']['local']==ref['before']['bin']
  command='write ++enc='+enc+' ++ff='+ff+' !cat >'+str(got) if verb=='write' else '%!cat >'+str(got)+'; printf kept'
  actual=run(setup+[command,'write! ++enc=utf-8 '+str(saved)]);rust_saved=list(saved.read_bytes()) if saved.exists() else None;rust_child=list(got.read_bytes()) if got.exists() else None;expected_after={k:ref['after'][k] for k in ['fenc','ff','eol','bomb']}
  match=parity and actual['text']==points(ref['points']) and actual['file_options']==expected_after and actual['options']['bin']['local']==ref['after']['bin'] and rust_saved==native_saved and rust_child==native_child and not ref['write_error'] and current.read_bytes()==b'base\n' and body.read_bytes()==bytes(data) and initial.read_bytes()==original_init
  row={'native':ref,'state_parity':parity,'before_rust':before,'rust':actual,'native_saved':native_saved,'rust_saved':rust_saved,'native_child':native_child,'rust_child':rust_child,'matched':match};rows.append(row)
  if not match:failures.append(row)
Path('/tmp/rust-vim-shell-encoding.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False));print('Real Ex shell encoding',len(rows),'failures',len(failures));assert len(rows)==960 and not failures
