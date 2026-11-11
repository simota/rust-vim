#!/usr/bin/env python3
"""未マップHome/Endを各モードでNativeの全状態・register bytesへ比較する。"""
import json,os,re,subprocess,tempfile,sys
sys.dont_write_bytecode=True
from pathlib import Path
from mapping_reference import native_state,quote
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
output=Path(os.environ.get('RV_HOME_END_OBSERVATIONS','target/home-end.jsonl'))
lookup={name:int(value) for name,value in re.findall(r'"([^"]+)" => (-?\d+),',Path('crates/rv-ex/src/options/terminal_codes/lookup.rs').read_text())}
names=['Home','End','kHome','kEnd','xHome','zHome','xEnd','zEnd']
initials=['  alpha beta\n\tgamma delta\n  omega tail','a\u0301β🙂\tzz\n  日 aa\nq','\nabc def\n']
templates=[('normal','jll~'),('count','jll2~'),('delete','jlld~'),('delete count','jlld2~'),('visual','jllv~d'),('insert','jlliX~Y\x1b'),('insert undo','jlliX~Y\x1bu'),('insert redo','jlliX~Y\x1bu\x12'),('insert end undo','jAX~Y\x1bu'),('insert vertical','jlliX~`Y\x1b'),('command home','jll:s/a/Z/~\x7f\r'),('command end','jll:s/a/Z/\x02~\x7f\r')]
cases=[]
for initial in initials:
 for name in names:
  code=-lookup[name.lower()];pair=[code&255,(code>>8)&255]
  for prefix,mask in [('',0),('S-',2),('C-',4),('M-',8),('C-S-',6),('T-',128)]:
   for mode,typed in templates:
    cases.append({'name':prefix+name,'mode':mode,'initial':initial,'commands':[],'keys':typed+'\x1b','pair':pair,'mask':mask})
assert len(cases)==1728
for case in cases.copy():
 if case['mode']=='normal':
  for mode,keys in [('delete undo','jlld~u'),('delete redo','jlld~u\x12'),('delete repeat','jlld~.')]:
   cases.append(dict(case,mode=mode,keys=keys+'\x1b'))
assert len(cases)==2160
for case in cases[:1728]:
 if case['mode']=='normal':
  for mode,keys in [('insert empty','jlli~\x1b'),('insert prior empty','iPRE\x1bjlli~\x1b')]:
   cases.append(dict(case,mode=mode,keys=keys+'\x1b'))
assert len(cases)==2448
for case in cases[:576]:
 if case['mode']=='normal':
  for mode,keys in [('yank','jlly~'),('change','jllc~Z\x1b'),('visual yank','jllv~y'),('visual change','jllv~cZ\x1b')]:
   cases.append(dict(case,mode=mode,keys=keys+'\x1b'))
assert len(cases)==2640
registers='"0123456789-abcdefghijklmnopqrstuvwxyz.:/%#'
marks='abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>'
with output.open('w') as log:
 for index,case in enumerate(cases):
  with tempfile.TemporaryDirectory(prefix='rv-special-map-') as directory:
   root=Path(directory);file=root/'vim-input';text=case['keys']
   mask=case['mask'];parameter=1+bool(mask&2)+2*bool(mask&8)+4*bool(mask&4)+8*bool(mask&128)
   physical=b'\x1b[777;'+str(parameter).encode()+b'~'
   steps={index:physical if char=='~' else b'\x1bOB' for index,char in enumerate(text) if char in '~`'}
   base=case['name'].split('-')[-1]
   commands=['set <'+base+'>=\x1b[777;*~']
   native=native_state(case['initial'],'',text,root,register_bytes=True,finish_normal_observation=True,key_steps=steps,terminal_commands=commands)
   native_file=list(file.read_bytes());assert bytes(native_file)==(case['initial']+'\n').encode()
   positions={str(at):[case['pair'],case['mask']] for at,c in enumerate(text) if c=='~'}
   positions.update({str(at):[[107,100],0] for at,c in enumerate(text) if c=='`'})
   program={'commands':case['commands'],'keys':text,'terminal_keys':positions,'observe_register_bytes':True,'physical_keys':True,'startup_cursor':False,'key_delay_ms':10}
   (root/'program').write_text(json.dumps(program));file.write_text(case['initial']+'\n')
   rust_process=subprocess.run(['target/debug/examples/ex-driver',str(file),str(root/'program'),'--commands'],capture_output=True,text=True,timeout=10)
   assert rust_process.returncode==0,(index,case,rust_process.stderr)
   rust=json.loads(rust_process.stdout);item={'case':index,'input':case,'native':native,'rust':rust,'file_bytes':list(file.read_bytes()),'native_file_bytes':native_file,'native_exit':json.loads((root/'observer-exit.json').read_text())['exit'],'rust_exit':rust_process.returncode};log.write(json.dumps(item,ensure_ascii=False)+'\n');log.flush()
   assert native==rust,item
   assert file.read_bytes()==(case['initial']+'\n').encode()
   if index%100==0:print('home/end',index,len(cases),'matched',flush=True)
print('Home/End:',len(cases),'states/register bytes matched')
