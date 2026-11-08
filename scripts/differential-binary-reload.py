#!/usr/bin/env python3
"""新規bufferと再読込のbinary設定所有を24件比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));cases=list(itertools.product([False,True],[False,True],[False,True],[None,'bin','nobin']))
with tempfile.TemporaryDirectory(prefix='rv-next-binary-reload-') as d:
 root=Path(d);(root/'a').write_bytes(b'base\n');(root/'b').write_bytes(b'A\x80B\n');(root/'cases').write_text(json.dumps(cases))
 (root/'probe').write_text('''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofsync
let result=[]
for case in json_decode(join(readfile('cases'),"\\n"))
 setglobal nobin
 edit! a
 execute 'setglobal '.(case[0] ? 'bin' : 'nobin')
 execute 'setlocal '.(case[1] ? 'bin' : 'nobin')
 let command='edit!'.(case[3] is v:null ? '' : ' ++'.case[3]).' '.(case[2] ? 'a' : 'b')
 let v:errmsg=''
 silent! execute command
 call add(result,{'input':case,'command':command,'error':v:errmsg,'binary':&l:bin,'global_binary':&g:bin,'fenc':&fenc,'text':map(getline(1,'$'),'str2list(v:val,1)')})
 bwipeout! a
 if bufexists('b') | bwipeout! b | endif
endfor
call writefile([json_encode(result)],'result')
qa!
''')
 subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,check=True,capture_output=True,timeout=30)
 rows=json.loads((root/'result').read_text());assert len(rows)==24
 Path('/tmp/rust-vim-binary-reload-native.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':24,'observations':rows},indent=2))
 print('Native binary reload',len(rows))
 for x in rows:
  if x['input'][-1] is None:print(x)

rows=[];failures=[]
with tempfile.TemporaryDirectory(prefix='rv-binary-reload-compare-') as d:
 root=Path(d);a=root/'a';b=root/'b';a.write_bytes(b'base\n');b.write_bytes(b'A\x80B\n')
 for ref in json.loads(Path('/tmp/rust-vim-binary-reload-native.json').read_text())['observations']:
  global_bin,local,same,flag=ref['input']
  commands=['setglobal '+('bin' if global_bin else 'nobin'),'setlocal '+('bin' if local else 'nobin'),'edit!'+(' ++'+flag if flag else '')+' '+str(a if same else b)]
  program=root/'program';program.write_text(json.dumps({'commands':commands,'observe_native_codepoints':True,'observe_file_options':True,'observed_options':['bin']}))
  actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(a),str(program),'--commands'],text=True).splitlines()[-1]);points=[]
  for i,line in enumerate(ref['text']):
   if i:points.append(10)
   points.extend(line)
  matched=actual['text']==points and actual['file_options']['fenc']==ref['fenc'] and actual['options']['bin']=={'local':ref['binary'],'global':ref['global_binary']}
  row={'native':ref,'rust':actual,'matched':matched};rows.append(row)
  if not matched:failures.append(row)
Path('/tmp/rust-vim-binary-reload.json').write_text(json.dumps({'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False));print('Binary reload',len(rows),'failures',len(failures));assert len(rows)==24 and not failures
