#!/usr/bin/env python3
"""binaryの読込288を固定Vim 8.2と比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));version=subprocess.check_output([str(vim),'--version'],text=True);assert version.splitlines()[1]=='Included patches: 1-3995'
data=[b'A\x80B\n',b'\xef\xbb\xbfA\n',b'A\r\nB\r\n',b'A\rB\r',b'A\nB',b'',b'\0A\r\n',b'A\x1a\n']
cases=[(list(b),override,binary,encoding,ff,verb) for b,override,binary,encoding,ff,verb in itertools.product(data,[None,'bin','nobin'],[False,True],[''],[None,'dos','mac'],['edit','read'])]
with tempfile.TemporaryDirectory(prefix='rv-next-binary-') as d:
 root=Path(d);(root/'saved').mkdir()
 for i,(b,*_) in enumerate(cases):(root/str(i)).write_bytes(bytes(b))
 (root/'cases').write_text(json.dumps(cases))
 (root/'probe').write_text('''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup
let cases=json_decode(join(readfile('cases'),"\\n"))
let result=[]
for index in range(len(cases))
 enew!
 let case=cases[index]
 execute 'setlocal '.(case[2] ? 'binary' : 'nobinary').' fenc=utf-8 ff=unix nobomb eol'
 call setline(1,'base')
 let command=case[5].(case[5]=='edit' ? '!' : '').(case[1] is v:null ? '' : ' ++'.case[1]).(case[3] is v:null ? '' : ' ++enc='.case[3]).(case[4] is v:null ? '' : ' ++ff='.case[4]).' '.index
 let v:errmsg=''
 silent! execute command
 let row={'command':command,'read_error':v:errmsg,'points':map(getline(1,'$'),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")'),'options':{'binary':&bin,'encoding':&fenc,'format':&ff,'endofline':&eol,'bom':&bomb,'readonly':&ro}}
 let v:errmsg=''
 silent! execute 'write! saved/'.index
 let row.write_error=v:errmsg
 call add(result,row)
 bwipeout!
endfor
call writefile([json_encode(result)],'result')
qa!
''')
 proc=subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=120)
 observations=json.loads((root/'result').read_text());assert len(observations)==len(cases)==288
 for i,row in enumerate(observations):row.update(input=cases[i],saved=list((root/'saved'/str(i)).read_bytes()) if (root/'saved'/str(i)).exists() else None)
 Path('/tmp/rust-vim-binary-empty-encoding-native.json').write_text(json.dumps({'reference':str(vim.resolve()),'version':version,'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'native_exit':proc.returncode,'observed':len(observations),'observations':observations},indent=2))
 print('Native binary observations',len(observations),'read errors',sum(bool(x['read_error']) for x in observations),'write errors',sum(bool(x['write_error']) for x in observations),flush=True)

import json,subprocess,tempfile
from pathlib import Path
native=json.load(open('/tmp/rust-vim-binary-empty-encoding-native.json'))['observations'];rows=[];fail=[]
with tempfile.TemporaryDirectory(prefix='rv-binary-read-') as d:
 p=Path(d);current=p/'current';other=p/'other';saved=p/'saved';initial=b'base\n'
 for ref in native:
  data,override,local,encoding,ff,verb=ref['input'];current.write_bytes(initial);other.write_bytes(bytes(data));saved.unlink(missing_ok=True)
  command=verb+('!' if verb=='edit' else '')+(' ++'+override if override else '')+(' ++enc='+encoding if encoding is not None else '')+(' ++ff='+ff if ff else '')+' '+str(other)
  (p/'program').write_text(json.dumps({'commands':['setlocal '+('bin' if local else 'nobin'),command,'write! '+str(saved)],'observe_file_options':True,'observe_native_codepoints':True,'observed_options':['bin'],'observe_message':True}))
  proc=subprocess.run(['target/debug/examples/ex-driver',str(current),str(p/'program'),'--commands'],capture_output=True,text=True,check=True)
  rust=json.loads(proc.stdout.splitlines()[-1]);points=[]
  for i,line in enumerate(ref['points']):
   if i:points.append(10)
   points.extend(line)
  opts=ref['options'];expected={'fenc':opts['encoding'],'ff':opts['format'],'eol':opts['endofline'],'bomb':opts['bom']}
  got_saved=list(saved.read_bytes()) if saved.exists() else None;expected_saved=None if ref['write_error'] else ref['saved']
  match=rust['text']==points and rust['file_options']==expected and rust['options']['bin']['local']==opts['binary'] and got_saved==expected_saved
  row={'native':ref,'rust':rust,'saved':got_saved,'expected_saved':expected_saved,'matched':match};rows.append(row)
  if not match:fail.append(row)
Path('/tmp/rust-vim-binary-empty-encoding.json').write_text(json.dumps({'observed':len(rows),'observations':rows,'failures':fail},ensure_ascii=False))
print('Binary read288',len(rows),'failures',len(fail));assert len(rows)==288 and not fail
