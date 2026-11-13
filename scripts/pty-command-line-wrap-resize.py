#!/usr/bin/env python3
"""長いEx入力を異なる端末幅と実際のSIGWINCHで比較する。"""
from pathlib import Path
import fcntl,json,os,pty,resource,select,shutil,signal,struct,subprocess,tempfile,termios,time
ROOT=Path(__file__).resolve().parents[1];SCREEN=str(ROOT/'target/debug/examples/command-wrap-screen');VIM=shutil.which('vim');BINARY=str(ROOT/'target/debug/rust-vim');TEXT=b'abcdef\nnext\nlast\n'
def observe(label,native,initial,command,steps):
 with tempfile.TemporaryDirectory(prefix='rv-command-wrap-size-') as directory:
  source=Path(directory)/'source';saved=Path(directory)/'saved';source.write_bytes(TEXT)
  master,slave=pty.openpty();rows,cols=initial
  fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',rows,cols,0,0));before=termios.tcgetattr(slave)
  raw=bytearray();geometry=[(0,rows,cols)]
  def own_terminal():
   resource.setrlimit(resource.RLIMIT_CORE,(0,0));os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0);assert os.tcgetpgrp(0)==os.getpgrp()
  args=[VIM,'-Nu','NONE','-N','-n','-i','NONE'] if native else [BINARY]
  process=subprocess.Popen(args+[str(source)],stdin=slave,stdout=slave,stderr=slave,preexec_fn=own_terminal,env={**os.environ,'TERM':'xterm-256color'})
  def pump(seconds):
   end=time.monotonic()+seconds
   while time.monotonic()<end:
    if select.select([master],[],[],min(.01,max(0,end-time.monotonic())))[0]:raw.extend(os.read(master,65536))
  def screen():
   result=json.loads(subprocess.check_output([SCREEN],input=json.dumps([list(raw),geometry]).encode(),timeout=10))
   return {'cursor':result['cursor'],'rows':[''.join(row).rstrip().replace(directory,'<root>') for row in result['grid']]}
  def wait(predicate):
   end=time.monotonic()+10
   while not predicate():
    if process.poll() is not None:
     assert predicate(),(process.returncode,list(raw))
     return
    assert time.monotonic()<end,list(raw)
    pump(.02)
  def wait_exit():
   end=time.monotonic()+10
   while process.poll() is None:
    assert time.monotonic()<end,list(raw)
    pump(.02)
  try:
   wait(lambda: screen()['rows'][0]=='abcdef' and not termios.tcgetattr(slave)[3]&termios.ISIG)
   os.write(master,b':set noro\r');pump(.2);os.write(master,command);pump(.3)
   snapshots=[screen()]
   for step in steps:
    if isinstance(step,tuple):
     # 実変更はkernelがforeground pgrpへ通知し、同寸法時だけ明示signalを補う。
     changed=(rows,cols)!=step
     rows,cols=step;geometry.append((len(raw),rows,cols));fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',rows,cols,0,0))
     if not changed:process.send_signal(signal.SIGWINCH)
    else:os.write(master,step)
    pump(.3);snapshots.append(screen())
   os.write(master,(':wq! ++enc=utf-8 '+str(saved)+'\r').encode());wait_exit()
   result={'label':label,'native':native,'snapshots':snapshots,'raw':list(raw),'geometry':geometry,'saved':list(saved.read_bytes()),'source':list(source.read_bytes()),'exit':process.wait(),'restored':termios.tcgetattr(slave)==before}
   assert bytes(result['saved'])==TEXT and bytes(result['source'])==TEXT and result['exit']==0 and result['restored']
   return result
  except BaseException:
   ROOT.joinpath('target/command-line-wrap-resize-unexpected.json').write_text(json.dumps({'label':label,'native':native,'raw':list(raw),'geometry':geometry,'exit':process.poll(),'saved':list(saved.read_bytes()) if saved.is_file() else None,'source':list(source.read_bytes()),'restored':termios.tcgetattr(slave)==before}));raise
  finally:
   if process.poll() is None:process.kill();process.wait()
   os.close(master);os.close(slave)
fixtures=[
 *[(f'width-{cols}',(12,cols),b':'+b'x'*85,[b'\x08'*10,b'Y',b'\x03',b'\x0c']) for cols in [20,40,120]],
 ('wider',(24,80),b':'+b'x'*85,[(24,120),b'Y',b'\x03',b'\x0c']),
 ('narrower',(24,80),b':'+b'x'*85,[(24,40),b'Y',b'\x03',b'\x0c']),
 ('shrink-then-resize',(24,80),b':'+b'x'*85,[b'\x08'*20,(24,120),b'Y',b'\x03',b'\x0c']),
 ('height',(24,80),b':'+b'x'*170,[(12,80),(30,80),b'Y',b'\x03',b'\x0c']),
]
if __name__=='__main__':
 assert subprocess.check_output([VIM,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
 results=[]
 for label,initial,command,steps in fixtures:
  result={'label':label}
  for key,native in [('native',True),('rust',False)]:
   result[key]=observe(label,native,initial,command,steps)
  result['differences']=[key for key in ['snapshots','saved','source','exit','restored'] if result['native'][key]!=result['rust'][key]]
  results.append(result)
  ROOT.joinpath('target/command-line-wrap-resize-pty.json').write_text(json.dumps({'observations':results}))
  print(label,result['differences'],flush=True)
 assert len(results)==7
 assert not any(row['differences'] for row in results)
 print('Command line wrap resize: 7 Main/Native PTY pairs matched',flush=True)
