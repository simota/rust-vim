#!/usr/bin/env python3
"""MVPのbang拒否とrange/searchの先行効果を全状態・診断全文で照合する。"""
import json,os,subprocess,tempfile
from pathlib import Path
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
base=[('delete',''),('d',''),('yank',''),('y',''),('move','1'),('m','1'),('copy','1'),('co','1'),('t','1'),('print',''),('p',''),('undo',''),('u',''),('earlier','1'),('ea','1'),('later','1'),('lat','1'),('undolist',''),('undol',''),('&',''),('~',''),('vglobal','/a/p'),('v','/a/p')]
base += [(prefix+suffix,'' if suffix=='mapclear' else 'a x') for prefix in ['n','v','s','x','o','i','c'] for suffix in ['map','noremap','unmap','mapclear']]
cases=[span+name+'!'+(' '+arg if arg else '') for name,arg in base for span in ['', '99', '%', '/beta/', '/missing/', '2;99', '0-2']]
cases += ['set sw? | '+name+'!'+(' '+arg if arg else '')+' | set nu' for name,arg in base[:23]]
assert len(cases)==len(set(cases))==380
cases += ["'a"+name+'!'+(' '+arg if arg else '') for name,arg in base]
cases += ['?missing?delete!','?beta?delete!','/alpha/delete!','0;/missing/delete!']
assert len(cases)==len(set(cases))==435
output=Path(os.environ.get('RV_COMMAND_BANG_OBSERVATIONS','target/command-bang.json'));output.parent.mkdir(parents=True,exist_ok=True)
initial=b'alpha\n beta\nlast\n';rows=[]
from mapping_reference import native_state
with tempfile.TemporaryDirectory(prefix='rv-command-bang-') as directory:
 root=Path(os.environ.get('RV_COMMAND_BANG_FIXTURE',directory));root.mkdir(parents=True,exist_ok=True);driver=str(Path('target/debug/examples/ex-driver').resolve())
 try:
  for index,command in enumerate(cases):
   case_root=root/str(index);case_root.mkdir(exist_ok=True)
   keys=':'+command+'\r'
   native=native_state(initial.decode().rstrip('\n'),'',keys,case_root,observed_options=['nu'],capture_messages=True)
   metadata=json.loads((case_root/'observer-exit.json').read_text());native_file=list((case_root/'vim-input').read_bytes())
   source=case_root/'vim-input';source.write_bytes(initial)
   program={'commands':[],'keys':keys+'\x1b','physical_keys':True,'observe_output':True,'observed_options':['nu']};(case_root/'program.json').write_text(json.dumps(program))
   run=subprocess.run([driver,str(source),str(case_root/'program.json'),'--commands'],capture_output=True,text=True,timeout=10);assert run.returncode==0,(index,run.stderr)
   rust=json.loads(run.stdout);rust_file=list(source.read_bytes())
   rows.append({'case':index,'command':command,'keys':keys,'native_meta':metadata,'native':native,'rust':rust,'native_file':native_file,'rust_file':rust_file,'native_exit':metadata['exit'],'rust_exit':run.returncode,'differences':[key for key in native if native[key]!=rust.get(key)]+([] if native_file==rust_file==list(initial) else ['file'])})
   if (index+1)%20==0:print(index+1,len(cases),'differences',sum(bool(row['differences']) for row in rows),flush=True);output.write_text(json.dumps(rows))
 finally:output.write_text(json.dumps(rows))
assert len(rows)==435 and all(row['native_meta']['mode']=='n' and row['native_meta']['error'] for row in rows) and not any(row['differences'] for row in rows),[(row['case'],row['command'],row['differences']) for row in rows if row['differences']]
print('Command bang: 435 complete states/diagnostics/original files matched Vim 8.2',flush=True)
