#!/usr/bin/env python3
"""子シェルへの端末受渡し後にraw modeと起動前termiosが復元されることを検証する。"""
import fcntl,json,os,pty,select,struct,subprocess,termios,time
from pathlib import Path
observations=[];output=Path(os.environ.get('RV_COOKED_TERMINAL_OBSERVATIONS','/tmp/rust-vim-cooked-terminal-pty.json'))
cases=[(mode,False,False) for mode in ['success','spawn-error','error','panic']]
cases += [(mode,True,False) for mode in ['success','spawn-error','error','panic']]
cases += [('spawn-error',False,True)]
def own_terminal():
 os.setsid();fcntl.ioctl(1,termios.TIOCSCTTY,0)
for mode,custom,redirected in cases:
 master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
 if custom:
  before[1]&=~termios.ONLCR;before[6][termios.VERASE]=b'\x08';termios.tcsetattr(slave,termios.TCSANOW,before)
 process=subprocess.Popen(['target/debug/examples/cooked-terminal-driver',mode],stdin=subprocess.DEVNULL if redirected else slave,preexec_fn=own_terminal if redirected else None,stdout=slave,stderr=slave,env={**os.environ,'TERM':'xterm-256color'});data=bytearray()
 def wait(token):
  end=time.monotonic()+10
  while token not in data:
   assert process.poll() is None and time.monotonic()<end,(mode,token,data[-1200:])
   if select.select([master],[],[],.02)[0]:data.extend(os.read(master,65536))
 try:
  if mode=='success':
   wait(b'COOKED_READY');cooked=termios.tcgetattr(slave);assert cooked[3]&termios.ICANON and cooked[3]&termios.ECHO
   os.write(master,b'payload\n');wait(b'CHILD:payload')
  wait(b'RAW_RETURN');raw=termios.tcgetattr(slave);assert not raw[3]&termios.ICANON and not raw[3]&termios.ECHO
  os.write(master,b'q');wait(b'RESTORED');assert process.wait(timeout=10)==0
  after=termios.tcgetattr(slave);assert after==before,(mode,before,after)
  assert b'\x1b[?1049l' in data and b'\x1b[?1049h' in data
  item={'mode':mode,'custom':custom,'stdin_redirected':redirected,'raw':list(data),'canonical_off_after_return':True,'termios_restored':True,'exit':process.returncode};observations.append(item);output.write_text(json.dumps(observations));print('cooked terminal',mode,'restored',flush=True)
 finally:
  if process.poll() is None:process.kill();process.wait()
  os.close(master);os.close(slave)
assert len(observations)==9
