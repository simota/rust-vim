#!/usr/bin/env python3
"""実アプリの入力protocol・read分割・保存・termiosをNativeへ比較する。"""
import fcntl,json,os,pty,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
vim=shutil.which('vim')
output=Path(os.environ.get('RV_KEY_PTY_OBSERVATIONS','/tmp/rust-vim-key-pty.json'))
original_steps=[(b'iA',.1),(b'\x1bxB',.1),(b'\x1b',1.2),(b'x',.1),(b':wq\r',.1)]
cases=[
 ('default-original',[],None,original_steps,b'\n'),
 ('explicit-alt-original',[([242,248],[27,120])],None,original_steps,'Aø\n'.encode()),
 ('utf8',[],None,[(b'i'+ 'λ日é'.encode(),.1),(b'\x1b',1.2),(b':wq\r',.1)],'λ日é\n'.encode()),
 ('utf8-fragments',[], 'set ttimeout ttimeoutlen=20',[(b'i\xe6',.08),(b'\x97',.08),(b'\xa5',.08),(b'\x1b',.1),(b':wq\r',.1)],'日\n'.encode()),
 ('invalid-ff',[],None,[(b'i\xff',.1),(b'\x1b',1.2),(b':wq\r',.1)],'ÿ\n'.encode()),
 ('invalid-prefix',[],None,[(b'i\xc3(', .1),(b'\x1b',1.2),(b':wq\r',.1)],'Ã\n'.encode()),
 ('no-terminal-timeout',[([242,248],[27,120])],'set notimeout nottimeout',[(b'i\x1b',.16),(b'x',.1),(b'\x1b',.16),(b':wq\r',.1)],'ø\n'.encode()),
 ('zero-timeout-ready-code',[([242,248],[27,120])],'set ttimeoutlen=0',[(b'i\x1bx',.1),(b'\x1b:wq\r',.1)],'ø\n'.encode()),
 ('overlong-ascii',[],None,[(b'i\xc1\x80',.1),(b'\x1b',1.2),(b':wq\r',.1)],b'@\n'),
 ('changed-code',[], 'set <M-x>=ZX',[(b'iZX',.1),(b'\x1b',1.2),(b':set <M-x>=ZY\r',.1),(b'aZY',.1),(b'\x1b',1.2),(b':wq\r',.1)],'øø\n'.encode()),
]
def run(native,codes,config,steps):
 with tempfile.TemporaryDirectory(prefix='rust-vim-key-') as directory:
  root=Path(directory);target=root/'new.txt';master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave);raw=bytearray();stages=[]
  args=[vim,'-Nu','NONE','-N','-n','-i','NONE'] if native else ['target/debug/rust-vim','-u','NONE']
  if codes:
   if native:args+=['-c','execute "set <M-x>=\\ex"']
   else:
    path=root/'codes.json';path.write_text(json.dumps(codes));args=['target/debug/examples/terminal-app-driver',str(path),'-u','NONE']
  if config:
   path=root/'config.vim';path.write_text(config+'\n')
   args+=['-S',str(path)] if native else ['-u',str(path)]
  proc=subprocess.Popen(args+[str(target)],stdin=slave,stdout=slave,stderr=slave,env={**os.environ,'TERM':'xterm-256color'})
  def pump(duration):
   end=time.monotonic()+duration
   while time.monotonic()<end:
    if select.select([master],[],[],min(.01,max(0,end-time.monotonic())))[0]:raw.extend(os.read(master,65536))
  try:
   end=time.monotonic()+10
   while b'~' not in raw:assert proc.poll() is None and time.monotonic()<end,(native,bytes(raw[-1000:]));pump(.01)
   for index,(keys,delay) in enumerate(steps):
    os.write(master,keys);pump(delay)
    if steps==original_steps and index<4:
     screen=json.loads(subprocess.check_output(['target/debug/examples/command-screen','--full'],input=bytes(raw)))
     stages.append({'cursor':screen['cursor'],'line':screen['grid'][0]})
   end=time.monotonic()+10
   while proc.poll() is None:assert time.monotonic()<end,(native,bytes(raw[-1000:]));pump(.01)
   return {'exit':proc.wait(),'saved':list(target.read_bytes()),'termios_restored':termios.tcgetattr(slave)==before,'stages':stages,'raw':list(raw)}
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
if __name__=='__main__':
 assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
 observations=[];failures=[]
 for name,codes,config,steps,expected in cases:
  row={'case':name,'codes':codes,'config':config,'steps':[(list(k),d) for k,d in steps],'expected':list(expected)};observations.append(row)
  try:
   row['native']=run(True,codes,config,steps);row['rust']=run(False,codes,config,steps)
   if steps==original_steps:
    texts=['A','AøB','AøB','Aø'] if codes else ['A','','','']
    columns=[1,3,2,1] if codes else [1,0,0,0]
    expected_stages=[{'cursor':[col,0],'line':list(text)+[' ']*(80-len(text))} for col,text in zip(columns,texts)]
    assert row['native']['stages']==row['rust']['stages']==expected_stages,(name,row['native']['stages'],row['rust']['stages'])
   for who in ['native','rust']:
    r=row[who]
    if r['exit']!=0 or not r['termios_restored'] or r['saved']!=list(expected):failures.append((name,who,r['saved']))
  finally:output.write_text(json.dumps(observations,ensure_ascii=False,indent=2))
  print('key pty',name,'failures',len(failures),flush=True)
 assert not failures,failures
 print('pty key: Native input/explicit codes/read fragments/saved bytes/terminal restoration matched',len(cases))
