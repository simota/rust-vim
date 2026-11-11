#!/usr/bin/env python3
"""診断用448条件。case59は既存のVisual Aのマーク差で失敗し、CI未登録。
入力/全状態比較は保持する。成功を主張する前に残差の解決が必要。
"""
import json,os,subprocess,tempfile,sys,shutil
sys.dont_write_bytecode=True
from pathlib import Path
from mapping_reference import native_state
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
output=Path(os.environ.get('RV_RECEIVED_CHAR_OBSERVATIONS','target/received-characters.jsonl'))
cases=[]
for base,character in [('a','a'),('A','A'),('1','1'),('2','2'),('?','?'),('>','>'),('-','-'),('Space',' ')]:
 for prefix,mask in [('S-',2),('C-',4),('M-',8),('T-',16),('C-S-',6),('M-S-',10),('C-M-',12),('C-M-S-',14)]:
  for mode,typed,rhs in [('n','~','x'),('i','i~\x1b','Z'),('o','d~','e'),('x','v~','d'),('c',':s/a/~/\r','x'),('macro','qa~q@a','x'),('macro put','qa~q@a"ap','x')]:
   name=prefix+base
   cases.append({'name':name,'character':character,'mask':mask,'mode':mode,'commands':[('n' if mode.startswith('macro') else mode)+'noremap <'+name+'> '+rhs],'keys':typed+'\x1b'})
assert len(cases)==448
with output.open('w') as log:
 for index,case in enumerate(cases):
  with tempfile.TemporaryDirectory(prefix='rv-received-char-') as directory:
   root=Path(directory)
   try:
    mask=case['mask'];parameter=1+bool(mask&2)+2*bool(mask&8)+4*bool(mask&4)+8*bool(mask&16)
    raw=b'\x1b[777;'+str(parameter).encode()+b'~'
    steps={at:raw for at,c in enumerate(case['keys']) if c=='~'}
    config='set <Char-'+str(ord(case['character']))+'>=\x1b[777;*~'
    native=native_state('abc def\nnext', '|'.join(case['commands']),case['keys'],root,register_bytes=True,finish_normal_observation=True,key_steps=steps,terminal_commands=[config])
    file=root/'vim-input';before=list(file.read_bytes());assert bytes(before)==b'abc def\nnext\n'
    program={'commands':[config]+case['commands'],'keys':case['keys']+'\x1b','key_delay_ms':10,'physical_keys':True,'observe_register_bytes':True,'received_character_keys':{str(at):[case['character'],mask] for at in steps}}
    (root/'program.json').write_text(json.dumps(program))
    p=subprocess.run(['target/debug/examples/ex-driver',str(file),str(root/'program.json'),'--commands'],capture_output=True,timeout=10)
    (root/'rust.stdout').write_bytes(p.stdout);(root/'rust.stderr').write_bytes(p.stderr);assert p.returncode==0
    rust=json.loads(p.stdout);row={'case':index,'input':case,'native':native,'rust':rust,'native_file_bytes':before,'file_bytes':list(file.read_bytes()),'observer_exit':json.loads((root/'observer-exit.json').read_text()),'rust_exit':p.returncode};log.write(json.dumps(row,ensure_ascii=False)+'\n');log.flush()
    assert native==rust,row
    assert before==row['file_bytes']
   except BaseException:
    shutil.copytree(root,Path(tempfile.mkdtemp(prefix=output.stem+'-failure-'+str(index)+'-',dir=output.parent)),dirs_exist_ok=True)
    raise
  if index%25==0:print('received characters',index,len(cases),'matched',flush=True)
print('Received characters:',len(cases),'states/register bytes matched')
