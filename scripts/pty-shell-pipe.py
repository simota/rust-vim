#!/usr/bin/env python3
"""シェルread/writeのstdio・Enter待ち・保存と端末復元をNativeと比較する。"""
import fcntl,json,os,pty,re,select,shutil,stat,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];NATIVE=shutil.which('vim');assert subprocess.check_output([NATIVE,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
output=Path('/tmp/rust-vim-shell-pipe-pty.json');rows=[]
initial=b'  aaa\nbbb\nccc\nddd\n'
cases=[('read','r',b'  X\nY\n',0,b'  aaa\n  X\nY\nbbb\nccc\nddd\n'),('read','0r',b'X\n',0,b'X\n  aaa\nbbb\nccc\nddd\n'),('read','$r',b'X',0,initial+b'X\n'),('read','2r',b'',0,initial),('read','r',b'ERR\n',7,b'  aaa\nERR\nbbb\nccc\nddd\n'),('write','w',b'child\n',0,initial),('write','2,3w',b'child\n',0,initial),('write','w',b'child\n',7,initial)]
def run(mode,command,data,status,expected,native):
 with tempfile.TemporaryDirectory(prefix='rust-vim-shell-io-pty-') as d:
  root=Path(d);source=root/'body';source.write_bytes(initial);state=root/'child.json';child=root/'child.py'
  child.write_text('import json,os,stat,sys\nfrom pathlib import Path\nsource=sys.stdin.buffer.read() if '+repr(mode=='write')+' else b""\nPath('+repr(str(state))+').write_text(json.dumps({"input":list(source),"tty":[os.isatty(i) for i in range(3)],"regular":[stat.S_ISREG(os.fstat(i).st_mode) for i in range(3)],"fifo":[stat.S_ISFIFO(os.fstat(i).st_mode) for i in range(3)]}))\nsys.stdout.buffer.write('+repr(data)+')\nraise SystemExit('+str(status)+')\n')
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
  def own():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
  argv=([NATIVE,'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(ROOT/'target/debug/rust-vim'),'-u','NONE'])+[str(source)]
  proc=subprocess.Popen(argv,stdin=slave,stdout=slave,stderr=slave,preexec_fn=own,env={**os.environ,'TERM':'xterm-256color','SHELL':'/bin/sh'});raw=bytearray()
  def pump(duration):
   end=time.monotonic()+duration
   while time.monotonic()<end:
    if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:raw.extend(os.read(master,65536))
  def wait(predicate):
   end=time.monotonic()+10
   while not predicate():
    if proc.poll() is not None:
     assert predicate(),(native,mode,command,proc.poll(),bytes(raw[-2000:]))
     return
    assert time.monotonic()<end,(native,mode,command,proc.poll(),bytes(raw[-2000:]))
    pump(.02)
  try:
   wait(lambda:b'aaa' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw));os.write(master,b':set nostmp\r');pump(.15);os.write(master,(':'+command+' !/usr/bin/python3 '+str(child)+'\r').encode());wait(state.exists)
   child_state=json.loads(state.read_text());assert child_state['tty']==[False,False,True],child_state;assert child_state['regular']==[False,False,False] and child_state['fifo']==[True,True,False],child_state
   assert bytes(child_state['input'])==(b'' if mode=='read' else b'bbb\nccc\n' if command=='2,3w' else initial),child_state
   needs_ack=mode=='write' or status!=0
   if needs_ack:
    wait(lambda:b'Press ENTER or type command to continue' in raw);assert proc.poll() is None;assert source.read_bytes()==initial
    if status:assert b'shell returned 7' in raw
    os.write(master,b'\r')
   pump(.2);os.write(master,b':wq\r');wait(lambda:proc.poll() is not None)
   result={'exit':proc.wait(),'child':child_state,'saved':list(source.read_bytes()),'termios_restored':termios.tcgetattr(slave)==before,'ack':needs_ack,'raw':list(raw)}
   assert result['exit']==0 and bytes(result['saved'])==expected and result['termios_restored'],result
   return result
  except Exception as error:return {'error':str(error),'exit':proc.poll(),'saved':list(source.read_bytes()),'raw':list(raw)}
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for mode,command,data,status,expected in cases:
 row={'mode':mode,'command':command,'data':list(data),'status':status,'expected':list(expected)};rows.append(row)
 for who,native in [('native',True),('rust',False)]:
  row[who]=run(mode,command,data,status,expected,native);output.write_text(json.dumps(rows));assert 'error' not in row[who],row
 print('Shell IO actual pty',mode,command,status,'passed',flush=True)

import re
import os,pty,fcntl,termios,struct,subprocess,select,time,json,tempfile,shutil
from pathlib import Path
global_rows=[]
for native in [True,False]:
 with tempfile.TemporaryDirectory(prefix='rust-vim-global-write-ack-') as d:
  root=Path(d);body=root/'body';body.write_text('  aaa\nbbb\nccc\nddd\n');count=root/'calls';child=root/'child.py';child.write_text('import sys\nfrom pathlib import Path\np=Path('+repr(str(count))+')\np.write_bytes((p.read_bytes() if p.exists() else b"")+b"X")\nsys.stdin.buffer.read()\n')
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
  def own():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
  args=([shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE'] if native else ['target/debug/rust-vim','-u','NONE'])+[str(body)]
  proc=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,preexec_fn=own,env={**os.environ,'TERM':'xterm-256color','SHELL':'/bin/sh'});raw=bytearray();row={'native':native};global_rows.append(row)
  def pump(t):
   end=time.monotonic()+t
   while time.monotonic()<end:
    if select.select([master],[],[],.02)[0]:raw.extend(os.read(master,65536))
  def wait(p):
   end=time.monotonic()+10
   while not p():
    if proc.poll() is not None:
     assert p(),bytes(raw[-1500:])
     return
    assert time.monotonic()<end,bytes(raw[-1500:]);pump(.02)
  try:
   wait(lambda:b'aaa' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw));os.write(master,b':set nostmp\r');pump(.15);os.write(master,(':g/[ac]/.w !/usr/bin/python3 '+str(child)+'\r').encode());wait(lambda:b'Press ENTER or type command to continue' in raw);pump(.15);row['calls_before_first_ack']=len(count.read_bytes());row['raw_before']=list(raw);raw.clear();os.write(master,b'\r');pump(.3);row['calls_after_first_ack']=len(count.read_bytes());row['second_prompt']=b'Press ENTER or type command to continue' in raw;row['raw_after']=list(raw)
   if row['second_prompt']:os.write(master,b'\r');pump(.2)
   os.write(master,b':q!\r');wait(lambda:proc.poll() is not None);row['exit']=proc.wait();row['restored']=termios.tcgetattr(slave)==before;print(native,{k:v for k,v in row.items() if not k.startswith('raw')},flush=True)
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave);Path('/tmp/rust-vim-shell-pipe-global-ack-pty.json').write_text(json.dumps(global_rows,indent=2))

assert all(r["calls_before_first_ack"]==r["calls_after_first_ack"]==2 and not r["second_prompt"] and r["exit"]==0 and r["restored"] for r in global_rows),global_rows
print("Shell IO global write: two children before one ACK, terminal restored")
