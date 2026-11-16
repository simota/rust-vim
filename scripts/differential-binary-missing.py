#!/usr/bin/env python3
"""missing readと新規editのbinary/空fencを20件比較する。"""
import hashlib,itertools,json,os,shutil,subprocess,tempfile
from pathlib import Path
output=Path(os.environ.get('RV_BINARY_MISSING_OBSERVATIONS','/tmp/rust-vim-binary-missing.json'));output.parent.mkdir(parents=True,exist_ok=True);native_output=output.with_name(output.stem+'-native.json')
vim=Path(shutil.which('vim'));cases=list(itertools.product(['read','edit!'],[False,True],[None,'bin','nobin','binary','nobinary']))
with tempfile.TemporaryDirectory(prefix='rv-next-binary-missing-') as d:
 root=Path(d);(root/'cases').write_text(json.dumps(cases))
 (root/'probe').write_text('''set enc=utf-8 nofsync
let cases=json_decode(join(readfile('cases'),"\\n"))
let result=[]
for case in cases
 enew!
 execute 'setlocal '.(case[1] ? 'bin' : 'nobin')
 call setline(1,'base')
 let command=case[0].(case[2] is v:null ? '' : ' ++'.case[2]).' missing'
 let caught=''
 redir => report
 try
  execute command
 catch
  let caught=matchstr(v:exception,'E[0-9]\\+:.*')
 endtry
 redir END
 call add(result,{'input':case,'command':command,'error':caught,'report':report,'binary':&bin,'text':getline(1,'$'),'fenc':&fenc,'ff':&ff})
 bwipeout!
endfor
call writefile([json_encode(result)],'result')
qa!
''')
 proc=subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,check=True,timeout=30)
 observations=json.loads((root/'result').read_text());assert len(observations)==20
 native_output.write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':20,'observations':observations},indent=2))
 for row in observations:
  if row['input'][0]=='read':print(row)

rows=[];failures=[]
with tempfile.TemporaryDirectory(prefix='rv-binary-missing-compare-') as d:
 root=Path(d);current=root/'current';empty=root/'empty';current.write_bytes(b'base\n');empty.write_bytes(b'')
 for ref in json.loads(native_output.read_text())['observations']:
  verb,local,flag=ref['input'];command=verb+(' ++'+flag if flag else '')+' '+str(root/'missing')
  program=root/'program';program.write_text(json.dumps({'commands':['read ++edit ++enc= '+str(empty),'setlocal '+('bin' if local else 'nobin'),command],'observe_file_options':True,'observed_options':['bin'],'observe_native_text':True,'observe_message':True}))
  actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(current),str(program),'--commands'],text=True).splitlines()[-1]);matched=actual['text']=='\n'.join(ref['text']) and actual['options']['bin']['local']==ref['binary'] and actual['file_options']['fenc']==ref['fenc'] and actual['file_options']['ff']==ref['ff'] and (actual['message'] or '').replace(str(root/'missing'),'missing')==(ref['error'] or ref['report'].strip('\r\n'))
  row={'native':ref,'rust':actual,'matched':matched};rows.append(row)
  if not matched:failures.append(row)
output.write_text(json.dumps({'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False));print('Binary missing',len(rows),'failures',len(failures));assert len(rows)==20 and not failures
