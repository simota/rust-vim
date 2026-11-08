#!/usr/bin/env python3
"""binaryの一時保存576を固定Vim 8.2と比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));version=subprocess.check_output([str(vim),'--version'],text=True);assert version.splitlines()[1]=='Included patches: 1-3995'
data=[b'A\x80B\n',b'\xef\xbb\xbfA\n',b'A\r\nB\r\n',b'A\rB\r',b'A\nB',b'',b'\0A\r\n',b'A\x1a\n']
cases=[(list(b),override,binary,encoding,ff) for b,override,binary,encoding,ff in itertools.product(data,[None,'bin','nobin'],[False,True],[None,'utf-8','cp932','latin1'],[None,'dos','mac'])]
with tempfile.TemporaryDirectory(prefix='rv-next-binary-write-') as d:
 root=Path(d);(root/'saved').mkdir()
 for i,(b,*_) in enumerate(cases):(root/str(i)).write_bytes(bytes(b))
 (root/'cases').write_text(json.dumps(cases))
 (root/'probe').write_text('''set enc=utf-8 nofixeol nofsync nobackup nowritebackup
function! Options()
 return {'binary':&bin,'encoding':&fenc,'format':&ff,'endofline':&eol,'bom':&bomb,'readonly':&ro}
endfunction
let cases=json_decode(join(readfile('cases'),"\\n"))
let result=[]
for index in range(len(cases))
 let case=cases[index]
 execute 'edit! ++enc=utf-8 ++bad=keep '.index
 execute 'setlocal '.(case[2] ? 'binary' : 'nobinary').' fenc=utf-8 ff=unix'
 let before=Options()
 let command='write!'.(case[1] is v:null ? '' : ' ++'.case[1]).(case[3] is v:null ? '' : ' ++enc='.case[3]).(case[4] is v:null ? '' : ' ++ff='.case[4]).' saved/'.index
 let v:errmsg=''
 silent! execute command
 call add(result,{'command':command,'error':v:errmsg,'points':map(getline(1,'$'),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")'),'before':before,'after':Options()})
 bwipeout!
endfor
call writefile([json_encode(result)],'result')
qa!
''')
 proc=subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=120)
 observations=json.loads((root/'result').read_text());assert len(observations)==len(cases)==576
 for i,row in enumerate(observations):row.update(input=cases[i],original=list((root/str(i)).read_bytes()),saved=list((root/'saved'/str(i)).read_bytes()) if (root/'saved'/str(i)).exists() else None)
 Path('/tmp/rust-vim-binary-write-native.json').write_text(json.dumps({'reference':str(vim.resolve()),'version':version,'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'native_exit':proc.returncode,'observed':len(observations),'observations':observations},indent=2))
 print('Native binary write observations',len(observations),'errors',sum(bool(x['error']) for x in observations),'option changes',sum(x['before']!=x['after'] for x in observations),flush=True)

import json,subprocess,tempfile
from pathlib import Path
refs=json.load(open('/tmp/rust-vim-binary-write-native.json'))['observations'];rows=[];fail=[]
with tempfile.TemporaryDirectory(prefix='rv-binary-write-') as d:
 p=Path(d);body=p/'body';meta=p/'meta';out=p/'out'
 for ref in refs:
  data,override,local,encoding,ff=ref['input'];body.write_bytes(bytes(data));out.unlink(missing_ok=True)
  before=ref['before'];meta.write_bytes((b'\xef\xbb\xbf' if before['bom'] else b'')+b'X'+(b'\n' if before['endofline'] else b''))
  setup=['edit! ++enc=utf-8 ++bad=keep '+str(body),'$read ++edit ++enc=utf-8 ++ff=unix '+str(meta),'undo','setlocal '+('bin' if local else 'nobin')]
  def run(commands):
   (p/'program').write_text(json.dumps({'commands':commands,'observe_file_options':True,'observe_native_codepoints':True,'observed_options':['bin'],'observe_message':True}))
   return json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(body),str(p/'program'),'--commands'],text=True).splitlines()[-1])
  pre=run(setup);points=[]
  for i,line in enumerate(ref['points']):
   if i:points.append(10)
   points.extend(line)
  expected_pre={'fenc':before['encoding'],'ff':before['format'],'eol':before['endofline'],'bomb':before['bom']}
  parity=pre['text']==points and pre['file_options']==expected_pre and pre['options']['bin']['local']==before['binary']
  command='write!'+(' ++'+override if override else '')+(' ++enc='+encoding if encoding else '')+(' ++ff='+ff if ff else '')+' '+str(out)
  actual=run(setup+[command]);saved=list(out.read_bytes()) if out.exists() else None;expected=None if ref['error'] else ref['saved']
  matched=parity and actual['text']==points and actual['file_options']==expected_pre and actual['options']['bin']['local']==ref['after']['binary'] and saved==expected
  row={'native':ref,'before_rust':pre,'state_parity':parity,'rust':actual,'saved':saved,'expected_saved':expected,'matched':matched};rows.append(row)
  if not matched:fail.append(row)
Path('/tmp/rust-vim-binary-write-compare.json').write_text(json.dumps({'observed':len(rows),'observations':rows,'failures':fail},ensure_ascii=False));print('Binary write576',len(rows),'failures',len(fail));assert len(rows)==576 and not fail
