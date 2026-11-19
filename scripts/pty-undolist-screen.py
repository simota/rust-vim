#!/usr/bin/env python3
"""Native全24×80セル/footer/cursorを、制御clockのRoot描画へ比較する。"""
import os,pty,fcntl,struct,termios,select,subprocess,tempfile,time,json,shutil
from pathlib import Path
output=Path(os.environ.get('RV_UNDOLIST_SCREEN_OBSERVATIONS','/tmp/rust-vim-undolist-screen-formal.json'));failures=[]
cases=[('empty','',None,''),('single','x',None,''),('linear','xxx',None,''),('branches','xxuiZ\x1b',None,''),('saved','x:w\rx:w\r',None,''),('hundred-seconds','x',1100,''),('old-date','x',50000,''),('silent','x',None,':nmap <silent> Q :undolist<CR>\r'),('paged',''.join('i'+chr(65+i%26)+'\x1bu' for i in range(30)),None,'')];out=[]
extra=[('empty-twice','',':undolist|undolist\r',[]),('empty-thrice','',':undolist|undolist|undolist\r',[])]
for keys in ['j','d','f','G']:
 extra.append(('page-'+keys,''.join('i'+chr(65+i%26)+'\x1bu' for i in range(55)),':undolist\r',[keys,'G']))
for label,steps in [('back-page',[' ','b','G']),('back-half',[' ','u','G']),('back-line',[' ','k','G']),('back-start',[' ','g','G']),('invalid',['x','G']),('invalid-control',['\x04','G'])]:
 extra.append((label,''.join('i'+chr(65+i%26)+'\x1bu' for i in range(55)),':undolist\r',steps))
for key in ['j','d','f']:
 extra.append(('ack-'+key,''.join('i'+chr(65+i%26)+'\x1bu' for i in range(55)),':undolist\r',['G',key]))
for count in [21,22]:
 extra.append(('ack-height-'+str(count),''.join('i'+chr(65+i%26)+'\x1bu' for i in range(count)),':undolist\r',['j']))
normal_contexts=[('normal-bang-x', 'x', ':undolist|normal! x\r'), ('normal-x', 'x', ':undolist|normal x\r'), ('normal-map', 'x:nmap Q x\r', ':undolist|normal Q\r'), ('normal-bang-map', 'x:nmap Q x\r', ':undolist|normal! Q\r'), ('normal-macro', 'xqaxq', ':undolist|normal! @a\r'), ('normal-nested-list', 'x:nmap Q :undolist<CR>x\r', ':normal Q\r'), ('normal-count-q', 'x', ':undolist|normal! 2Q\r'), ('normal-operator-q', 'x', ':undolist|normal! dQ\r'), ('normal-replace-q', 'x', ':undolist|normal! rQ\r')]
extra.extend((name,prelude,query,[]) for name,prelude,query in normal_contexts)
more_branches=''.join('i'+chr(65+i%26)+'\x1bu' for i in range(30))
for command in ['d','normal! x']:
 for label,response in [('page',' '),('quit','q'),('escape','\x1b')]:
  extra.append(('more-bar-'+command+'-'+label,more_branches,':undolist|'+command+'\r',[response]))
extra.append(('more-mapped-tail',more_branches+':nmap Q :undolist<CR>x\r','Q',[' ']))
extra.extend([
 ('print-before-list','x',':1p | undolist\r',[]),
 ('setting-before-list','x',':set report? | undolist\r',[]),
 ('range-before-list','x',':1,2p | undolist\r',[]),
 ('list-before-print','x',':undolist | 2p\r',[]),
 ('list-between-output','x',':1p | undolist | set report?\r',[]),
 ('print-before-empty-list','',':1p | undolist\r',[]),
 ('setting-before-empty-list','',':set report? | undolist\r',[]),
 ('empty-list-before-print','',':undolist | 2p\r',[]),
 ('list-then-print-page',more_branches,':1p | undolist | 2p\r',[' ']),
 ('list-then-print-cancel',more_branches,':1p | undolist | 2p\r',['q']),
])
cases.extend((name,prelude,None,'') for name,prelude,_,_ in extra)
for name,prelude,clock,setup in cases:
 with tempfile.TemporaryDirectory() as d:
  root=Path(d);source=root/'input';source.write_text('abcdef\nnext\nthird\nfourth\nfifth\n');master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave);p=subprocess.Popen([shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE','-c','call test_settime(1000)',str(source)],stdin=slave,stdout=slave,stderr=slave,env={**os.environ,'TERM':'xterm-256color'});data=bytearray();screens=[]
  def pump(seconds):
   end=time.monotonic()+seconds
   while time.monotonic()<end:
    if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:data.extend(os.read(master,65536))
  def send(keys):
   for c in keys:
    os.write(master,b'\x1b\x1b[0;0R' if c=='\x1b' else c.encode());pump(.01)
  def snapshot(stage):
   pump(.08);screen=json.loads(subprocess.check_output(['target/debug/examples/command-screen','--full'],input=bytes(data)));screens.append({'stage':stage,**screen})
  try:
   end=time.monotonic()+10
   while b'abcdef' not in data:assert time.monotonic()<end;pump(.02)
   send(':set ttimeout ttimeoutlen=20\r'+setup+prelude)
   if clock is not None:send(':call test_settime('+str(clock)+')\r')
   if name=='saved':
    deadline=time.monotonic()+10
    while True:
     complete=json.loads(subprocess.check_output(['target/debug/examples/command-screen','--full'],input=bytes(data)))
     if b'5L, 29B written' in data and complete['cursor']==[0,0]:break
     assert time.monotonic()<deadline,complete
     pump(.02)
    assert source.read_bytes()==b'cdef\nnext\nthird\nfourth\nfifth\n'
   send('\x0c');pump(.1);snapshot('before');query=next((query for label,_,query,_ in extra if label==name),':undolist\r');steps=next((steps for label,_,_,steps in extra if label==name),[]);send('Q' if setup else query);snapshot('listed')
   if name=='paged':send(' ');snapshot('page-space')
   for index,keys in enumerate(steps):send(keys);snapshot('step-'+str(index))
   send('\r');snapshot('enter');send('j');snapshot('motion');send('\x1b:q!\r');end=time.monotonic()+10
   while p.poll() is None:assert time.monotonic()<end;pump(.02)
   assert p.wait()==0 and termios.tcgetattr(slave)==before
   program={'name':name,'prelude':prelude,'clock':clock,'setup':setup,'query':query,'steps':steps};result=subprocess.run(['target/debug/examples/history-screen'],input=json.dumps(program),capture_output=True,text=True,timeout=10);assert result.returncode==0,(program,result.stderr);rust=json.loads(result.stdout)
   item={'input':program,'native':screens,'rust':rust,'native_raw':list(data),'native_file':list(source.read_bytes()),'terminal_restored':True,'timezone':os.environ.get('TZ')};out.append(item)
   if screens!=rust:failures.append(item)
   output.write_text(json.dumps({'observations':out,'failures':failures},ensure_ascii=False));print('undolist screen',name,'matched',screens==rust,flush=True)
  finally:
   if p.poll() is None:p.kill();p.wait()
   os.close(master);os.close(slave)
assert len(out)==52 and not failures,[i['input']['name'] for i in failures]
print(f'Undolist screens: {len(out)} inputs, {sum(len(item["native"]) for item in out)} full screens and terminal restoration matched')
