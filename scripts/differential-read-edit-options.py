#!/usr/bin/env python3
"""++editのmetadata・本文・実保存byteを非binaryの全1280組合せで比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
data=[b'A\x80B\n','日本\n'.encode(),b'\xff\n',b'A\r\nB\r\n',b'A',b'\xef\xbb\xbfA\n',b'\xef\xbb\xbf',b'']
cases=[(list(b),enc,ff,bad,edit) for b,enc,ff,bad,edit in itertools.product(data,[None,'utf-8','cp932','euc-jp','latin1'],[None,'unix','dos','mac'],[None,'keep','drop','X'],[False,True])]
assert len(cases)==1280
rows=[];failures=[];output=Path('/tmp/rust-vim-read-edit-options.json')
with tempfile.TemporaryDirectory(prefix='rv-read-edit-options-') as d:
 root=Path(d);(root/'saved').mkdir()
 for i,(b,*_) in enumerate(cases):(root/str(i)).write_bytes(bytes(b))
 (root/'cases').write_text(json.dumps(cases))
 (root/'probe').write_text('''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup
let cases=json_decode(join(readfile('cases'),"\\n"))
let result=[]
for index in range(len(cases))
 enew!
 file current
 setlocal nobinary fenc=utf-8 ff=unix nobomb eol noreadonly
 call setline(1,['base','second'])
 let case=cases[index]
 let command='read'.(case[4] ? ' ++edit' : '').(case[1] is v:null ? '' : ' ++enc='.case[1]).(case[2] is v:null ? '' : ' ++ff='.case[2]).(case[3] is v:null ? '' : ' ++bad='.case[3]).' '.index
 let v:errmsg=''
 silent! execute command
 let row={'command':command,'error':v:errmsg,'points':map(getline(1,'$'),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")'),'options':{'fenc':&fenc,'ff':&ff,'eol':&eol,'bomb':&bomb},'readonly':&ro,'name':bufname('%')}
 let v:errmsg=''
 silent! execute 'write! ++edit saved/'.index
 let row.write_error=v:errmsg
 call add(result,row)
 bwipeout!
endfor
call writefile([json_encode(result)],'result')
qa!
''')
 subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,check=True,capture_output=True,timeout=120)
 native=json.loads((root/'result').read_text());assert len(native)==1280
 current=root/'current';initial=b'base\nsecond\n'
 for index,((b,enc,ff,bad,edit),ref) in enumerate(zip(cases,native,strict=True)):
  saved=root/'saved'/str(index);native_saved=list(saved.read_bytes()) if saved.exists() else None;saved.unlink(missing_ok=True);current.write_bytes(initial)
  command='read'+(' ++edit' if edit else '')+(' ++enc='+enc if enc else '')+(' ++ff='+ff if ff else '')+(' ++bad='+bad if bad else '')+' '+str(root/str(index))
  (root/'program').write_text(json.dumps({'commands':[command,'write! ++edit '+str(saved)],'observe_file_options':True,'observe_native_codepoints':True,'observe_message':True}))
  proc=subprocess.run(['target/debug/examples/ex-driver',str(current),str(root/'program'),'--commands'],capture_output=True,text=True,check=True,timeout=10)
  actual=json.loads(proc.stdout.splitlines()[-1]);rust_saved=list(saved.read_bytes()) if saved.exists() else None
  points=[]
  for i,line in enumerate(ref['points']):
   if i:points.append(10)
   points.extend(line)
  expected_saved=None if ref['write_error'] else native_saved
  error='文字コードで表現できない' in (actual['message'] or '')
  matched=actual['text']==points and actual['file_options']==ref['options'] and rust_saved==expected_saved and bool(ref['write_error'])==error and not ref['error'] and current.read_bytes()==initial and (root/str(index)).read_bytes()==bytes(b)
  row={'case':cases[index],'native':ref,'native_saved':native_saved,'rust':actual,'rust_saved':rust_saved,'expected_saved':expected_saved,'matched':matched};rows.append(row)
  if not matched:failures.append(row)
  if (index+1)%128==0:print('Read ++edit options',index+1,'failures',len(failures),flush=True)
 output.write_text(json.dumps({'reference':str(Path(vim).resolve()),'sha256':hashlib.sha256(Path(vim).read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False))
assert len(rows)==1280 and not failures,len(failures)
print('Read ++edit: 1280 native metadata/text/physical-save states passed')
