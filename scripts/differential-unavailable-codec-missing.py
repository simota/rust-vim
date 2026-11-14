#!/usr/bin/env python3
"""元30条件を保持し、missing-fileの任意encoding名と失敗時設定を48件比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995';cases=list(itertools.product(['not-a-codec','cp-932','8bit-2byte-ms932','default','utf-16le','company-private-codec-1234567890','ucs-bom','ucs-4'],['edit!','read','read ++edit'],[False,True]));rows=[]
with tempfile.TemporaryDirectory(prefix='rv-fallback-missing-') as directory:
 p=Path(directory);(p/'base').write_bytes(b'\xef\xbb\xbfbase\r\n');(p/'cases').write_text(json.dumps(cases));(p/'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 nofixeol nofsync nobackup nowritebackup
let cases=json_decode(join(readfile('cases'),"\n"))
let rows=[]
for c in cases
 %bwipeout!
 set nobinary
 edit! base
 call cursor(1,1)
 let v:errmsg=''
 redir => output
 silent! execute 'unsilent '.c[1].' ++enc='.c[0].' ++'.(c[2] ? 'bin' : 'nobin').' absent'
 redir END
 call add(rows,{'input':c,'output':output,'error':v:errmsg,'fenc':&fenc,'ff':&ff,'bom':&bomb,'binary':&bin,'eol':&eol,'name':expand('%:t'),'points':map(getline(1,'$'),'str2list(v:val,1)')})
endfor
call writefile([json_encode(rows)],'result')
qa!
''');r=subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=p,capture_output=True,timeout=60);refs=json.loads((p/'result').read_text());assert len(refs)==48
 base=p/'base';absent=p/'absent';program=p/'program';initial=base.read_bytes();rows=[];failures=[]
 for ref in refs:
  name,verb,binary=ref['input'];command=verb+' ++enc='+name+' ++'+('bin' if binary else 'nobin')+' '+str(absent)
  program.write_text(json.dumps({'commands':[command],'observe_native_codepoints':True,'observe_file_options':True,'observe_message':True,'observed_options':['bin']}));proc=subprocess.run(['target/debug/examples/ex-driver',str(base),str(program),'--commands'],capture_output=True,text=True,timeout=10);assert proc.returncode==0,proc.stderr;actual=json.loads(proc.stdout.splitlines()[-1]);points=[]
  for n,line in enumerate(ref['points']):
   if n:points.append(10)
   points.extend(line)
  if ref['error']:
   assert ref['error'].endswith('file absent')
   expected_message=ref['error'][:-len('absent')]+str(absent)
  else:
   report=ref['output'].splitlines()[-1]
   assert report.startswith('"absent"')
   expected_message='"'+str(absent)+'"'+report[len('"absent"'):]
  expected={'ff':ref['ff'],'fenc':ref['fenc'],'eol':ref['eol'],'bomb':ref['bom']};matched=actual['text']==points and actual['file_options']==expected and actual['options']['bin']['local']==ref['binary'] and actual['message']==expected_message and Path(actual['registers']['%'][0]).name==ref['name'] and base.read_bytes()==initial and not absent.exists();row={'native':ref,'rust':actual,'matched':matched};rows.append(row)
  if not matched:failures.append(row)
Path('/tmp/rust-vim-unavailable-codec-missing.json').write_text(json.dumps({'observed':len(rows),'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observations':rows,'failures':failures},ensure_ascii=False))
print('Missing encoding file requests',len(rows),'failures',len(failures),flush=True)
assert len(rows)==48 and not failures
