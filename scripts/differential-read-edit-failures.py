#!/usr/bin/env python3
"""++editのopen前format初期化と、directory/permission/missingの違いを比較する。"""
import itertools,json,os,shutil,subprocess,tempfile
from pathlib import Path
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
rows=[];failures=[];output=Path('/tmp/rust-vim-read-edit-failures.json')
for kind,edit,ff,enc in itertools.product(['missing','directory','unreadable','character'],[False,True],[None,'dos'],[None,'cp932']):
 with tempfile.TemporaryDirectory(prefix='rv-read-edit-failure-') as d:
  root=Path(d);current=root/'current';current.write_bytes(b'base\n');prepared=root/'prepared';prepared.write_bytes(b'\xff\rX');(root/'directory').mkdir();(root/'character').symlink_to('/dev/null');unreadable=root/'unreadable';unreadable.write_bytes(b'Z\n');unreadable.chmod(0);saved=root/'saved'
  setup='read ++edit ++enc=latin1 ++ff=mac '+str(prepared)
  command='read'+(' ++edit' if edit else '')+(' ++ff='+ff if ff else '')+(' ++enc='+enc if enc else '')+' '+str(root/kind)
  (root/'probe').write_text('set enc=utf-8 nofixeol nofsync nobackup nowritebackup\nedit '+str(current)+'\n'+setup+'\nlet v:errmsg=""\nsilent! '+command+'\nlet result={"error":v:errmsg,"options":{"fenc":&fenc,"ff":&ff,"eol":&eol,"bomb":&bomb},"text":map(getline(1,"$"),"str2list(v:val,1)")}\nsilent! write! ++enc=utf-8 '+str(saved)+'\ncall writefile([json_encode(result)],"'+str(root/'native')+'")\nqa!\n')
  try:
   subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,check=True,capture_output=True,timeout=10)
   native=json.loads((root/'native').read_text());native_saved=list(saved.read_bytes());saved.unlink()
   (root/'program-read').write_text(json.dumps({'commands':[setup,command],'observe_file_options':True,'observe_native_codepoints':True,'observe_message':True}))
   read_proc=subprocess.run(['target/debug/examples/ex-driver',str(current),str(root/'program-read'),'--commands'],check=True,capture_output=True,text=True,timeout=10);read_state=json.loads(read_proc.stdout.splitlines()[-1]);read_error=read_state['message'] is not None
   (root/'program').write_text(json.dumps({'commands':[setup,command,'write! ++enc=utf-8 '+str(saved)],'observe_file_options':True,'observe_native_codepoints':True}))
   proc=subprocess.run(['target/debug/examples/ex-driver',str(current),str(root/'program'),'--commands'],check=True,capture_output=True,text=True,timeout=10);actual=json.loads(proc.stdout.splitlines()[-1]);rust_saved=list(saved.read_bytes())
   points=[]
   for i,line in enumerate(native['text']):
    if i:points.append(10)
    points.extend(line)
   matched=actual['text']==points and actual['file_options']==native['options'] and native_saved==rust_saved and bool(native['error'])==read_error and read_state['file_options']==native['options'] and current.read_bytes()==b'base\n'
   row={'kind':kind,'read_edit':edit,'ff':ff,'encoding':enc,'native':native,'rust':actual,'rust_read':read_state,'read_error':read_error,'native_saved':native_saved,'rust_saved':rust_saved,'matched':matched};rows.append(row)
   if not matched:failures.append(row)
  finally:unreadable.chmod(0o600)
 output.write_text(json.dumps({'uid':os.geteuid(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False,indent=2))
assert len(rows)==32 and not failures,len(failures)
print('Read ++edit failures: 32 Native metadata/text/save states matched')
