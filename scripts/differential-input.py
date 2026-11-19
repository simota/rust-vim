#!/usr/bin/env python3
import shutil
import os,pty,fcntl,termios,struct,subprocess,tempfile,json,time,select
from pathlib import Path
vim=os.environ.get('RV_REFERENCE_VIM',shutil.which('vim'));out=[];failures=[]
assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
output=Path(os.environ.get('RV_INPUT_OBSERVATIONS','/tmp/rust-vim-input-differential.json'))
driver=str(Path('target/debug/examples/input-driver').resolve())
cases=[('default',b'\x1b:'),('default',b'\x1bx'),('alt',b'\x1bx'),('default',b'\x1b[A'),('default',b'\x1bOA'),('default',b'\x1bOP'),('default',b'\x1b[Z'),('default','日λ😀'.encode()),('default',b'\t\r\n\x7f\0'),('default',b'\x1b[15~')]
for code in [b'\x1b[B',b'\x1b[C',b'\x1b[D',b'\x1bOB',b'\x1bOC',b'\x1bOD',b'\x1b[H',b'\x1b[F',b'\x1bOH',b'\x1bOF',b'\x1b[1~',b'\x1b[4~',b'\x1b[7~',b'\x1b[8~',b'\x1b[2~',b'\x1b[3~',b'\x1b[5~',b'\x1b[6~',b'\x1bOQ',b'\x1bOR',b'\x1bOS',b'\x1b[17~',b'\x1b[18~',b'\x1b[19~',b'\x1b[20~',b'\x1b[21~',b'\x1b[23~',b'\x1b[24~']:
 cases.append(('default',code))
cases += [('default-expired',b'\x1bx'),('alt-expired',b'\x1bx')]
cases += [('overlap-short',b'\x1bxy'),('overlap-long',b'\x1bxy'),('overlap-short-expired',b'\x1bx'),('overlap-long-expired',b'\x1bx')]

cases += [('overlap-short-prefix-expired',b'\x1bxy'),('overlap-long-prefix-expired',b'\x1bxy')]

for mode,keys in cases:
 with tempfile.TemporaryDirectory(prefix='rust-vim-termcode-native-') as directory:
  root=Path(directory);ready=root/'ready';state=root/'state';script=root/'init.vim';q=lambda p:"'"+str(p)+"'"
  prefix_consumed=root/'prefix-consumed'
  config=''
  if mode.startswith('overlap'):
   first,second=('\\ex','\\exy') if '-short' in mode else ('\\exy','\\ex')
   config='execute "set <M-x>='+first+'"\nexecute "set <M-y>='+second+'"\n'
  record_prefix=(
   f'if len(results)==1 | call writefile([], {q(prefix_consumed)}) | endif\n'
   if mode.endswith('-expired') else ''
  )
  script.write_text(
   config+('execute "set <M-x>=\\ex"\n' if mode.startswith('alt') else '')
   + f'let results=[]\ncall writefile(["ready"],{q(ready)})\n'
   + 'while 1\nlet c=getcharstr()\nif c==nr2char(4) | break | endif\n'
   + 'call add(results,{"chars":str2list(c,1)})\n'+record_prefix
   + f'endwhile\ncall writefile([json_encode(results)],{q(state)})\nqa!\n'
  )
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave);raw=bytearray();proc=subprocess.Popen([vim,'-Nu','NONE','-N','-n','-i','NONE','-S',str(script)],stdin=slave,stdout=slave,stderr=slave,env={**os.environ,'TERM':'xterm-256color'})
  def pump():
   if select.select([master],[],[],.01)[0]:raw.extend(os.read(master,65536))
  try:
   end=time.monotonic()+10
   while not ready.exists():assert proc.poll() is None and time.monotonic()<end;pump()
   end=time.monotonic()+10
   if mode.endswith('-expired'):
    prefix=2 if '-prefix-' in mode else 1
    os.write(master,keys[:prefix]);deadline=time.monotonic()+1.2
    while time.monotonic()<deadline:pump()
    while not prefix_consumed.exists():
     assert proc.poll() is None and time.monotonic()<end,(mode,bytes(raw))
     pump()
    os.write(master,keys[prefix:]+b'\x04')
   else:os.write(master,keys+b'\x04')
   while proc.poll() is None:assert time.monotonic()<end;pump()
   assert b'Error detected' not in raw,bytes(raw)
   row={'mode':mode,'bytes':list(keys),'keys':json.loads(state.read_text()),'exit':proc.wait(),'termios_restored':termios.tcgetattr(slave)==before,'raw':list(raw)};out.append(row);assert row['exit']==0 and row['termios_restored'] and row['keys'],row
   row['rust']=[]
   for bytewise in [False,True]:
    if mode.endswith('-expired'):
     prefix=2 if '-prefix-' in mode else 1
     chunks=([[byte] for byte in keys[:prefix]] if bytewise else [list(keys[:prefix])])+[None]+([[byte] for byte in keys[prefix:]] if bytewise else [list(keys[prefix:])])
    else:chunks=[[byte] for byte in keys] if bytewise else [list(keys)]
    result=subprocess.run([driver],input=json.dumps({'chunks':chunks,'alt':mode.startswith('alt'),'overlap':('short' if '-short' in mode else 'long') if mode.startswith('overlap') else None}),text=True,capture_output=True,timeout=10);assert result.returncode==0,result.stderr
    parsed=json.loads(result.stdout);row['rust'].append({'chunks':chunks,**parsed});output.write_text(json.dumps(out,ensure_ascii=False,indent=2))
    if parsed['events']!=row['keys'] or parsed['pending'][-1]:failures.append({'mode':mode,'bytes':list(keys),'bytewise':bytewise})
   print(mode,keys,'matched',flush=True)
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
assert not failures,failures
print('Input decoder: Native keys and all-bytes/bytewise chunks matched',len(out))
