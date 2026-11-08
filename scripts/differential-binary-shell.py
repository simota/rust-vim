#!/usr/bin/env python3
"""binaryのtempfile/pipe192を固定Vim 8.2と比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));version=subprocess.check_output([str(vim),'--version'],text=True);assert version.splitlines()[1]=='Included patches: 1-3995'
data=[b'A\x80B\n',b'\xef\xbb\xbfA\n',b'A\r\nB\r\n',b'A\nB']
cases=[(list(b),override,binary,temporary,encoding,verb) for b,override,binary,temporary,encoding,verb in itertools.product(data,[None,'bin','nobin'],[False,True],[False,True],[None,'cp932'],['read','write'])]
with tempfile.TemporaryDirectory(prefix='rv-next-binary-shell-') as d:
 root=Path(d);(root/'saved').mkdir();(root/'got').mkdir()
 for i,(b,*_) in enumerate(cases):(root/str(i)).write_bytes(bytes(b))
 (root/'cases').write_text(json.dumps(cases))
 (root/'probe').write_text('''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 shell=/bin/sh ffs=unix,dos nofixeol nofsync nobackup nowritebackup
function! Options()
 return {'binary':&bin,'encoding':&fenc,'format':&ff,'endofline':&eol,'bom':&bomb,'readonly':&ro}
endfunction
let cases=json_decode(join(readfile('cases'),"\\n"))
let result=[]
for index in range(len(cases))
 enew!
 let case=cases[index]
 execute 'setlocal '.(case[2] ? 'binary' : 'nobinary').' fenc=utf-8 ff=unix nobomb eol'
 execute 'set '.(case[3] ? 'shelltemp' : 'noshelltemp')
 call setline(1,'base')
 let before=Options()
 let command=case[5].(case[1] is v:null ? '' : ' ++'.case[1]).(case[4] is v:null ? '' : ' ++enc='.case[4]).' !cat '.(case[5]=='read' ? index : '>got/'.index)
 let v:errmsg=''
 silent! execute command
 let row={'command':command,'error':v:errmsg,'points':map(getline(1,'$'),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")'),'before':before,'after':Options()}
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
 observations=json.loads((root/'result').read_text());assert len(observations)==len(cases)==192
 for i,row in enumerate(observations):row.update(input=cases[i],saved=list((root/'saved'/str(i)).read_bytes()) if (root/'saved'/str(i)).exists() else None,child_input=list((root/'got'/str(i)).read_bytes()) if (root/'got'/str(i)).exists() else None)
 Path('/tmp/rust-vim-binary-shell-native.json').write_text(json.dumps({'reference':str(vim.resolve()),'version':version,'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'native_exit':proc.returncode,'observed':len(observations),'observations':observations},indent=2))
 print('Native binary shell observations',len(observations),'errors',sum(bool(x['error']) for x in observations),'option changes',sum(x['before']!=x['after'] for x in observations),flush=True)

import json,subprocess,tempfile
from pathlib import Path
refs=json.load(open('/tmp/rust-vim-binary-shell-native.json'))['observations'];rows=[];fail=[]
with tempfile.TemporaryDirectory(prefix='rv-binary-shell-') as d:
 p=Path(d);current=p/'current';other=p/'other';out=p/'out';child=p/'child'
 for ref in refs:
  data,override,local,temporary,encoding,verb=ref['input'];current.write_bytes(b'base\n');other.write_bytes(bytes(data));out.unlink(missing_ok=True);child.unlink(missing_ok=True)
  cmd=verb+(' ++'+override if override else '')+(' ++enc='+encoding if encoding else '')+' !cat '+(str(other) if verb=='read' else '>'+str(child))
  commands=['setlocal '+('bin' if local else 'nobin'),'set '+('shelltemp' if temporary else 'noshelltemp'),cmd,'write! '+str(out)]
  (p/'program').write_text(json.dumps({'commands':commands,'observe_file_options':True,'observe_native_codepoints':True,'observed_options':['bin'],'observe_message':True}))
  actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(current),str(p/'program'),'--commands'],text=True).splitlines()[-1]);points=[]
  for i,line in enumerate(ref['points']):
   if i:points.append(10)
   points.extend(line)
  opt=ref['after'];expected_opts={'ff':opt['format'],'fenc':opt['encoding'],'eol':opt['endofline'],'bomb':opt['bom']}
  saved=list(out.read_bytes()) if out.exists() else None;expected=None if ref['write_error'] else ref['saved'];got_child=list(child.read_bytes()) if child.exists() else None
  matched=actual['text']==points and actual['file_options']==expected_opts and actual['options']['bin']['local']==opt['binary'] and saved==expected and got_child==ref['child_input']
  row={'native':ref,'rust':actual,'saved':saved,'child_input':got_child,'matched':matched};rows.append(row)
  if not matched:fail.append(row)
Path('/tmp/rust-vim-binary-shell-compare.json').write_text(json.dumps({'observed':len(rows),'observations':rows,'failures':fail},ensure_ascii=False));print('Binary shell192',len(rows),'failures',len(fail));assert len(rows)==192 and not fail
