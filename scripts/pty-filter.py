#!/usr/bin/env python3
"""範囲filter後の保存と失敗・割込からの端末復元をNativeへ比較する。"""
import fcntl,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];NATIVE=shutil.which('vim');assert subprocess.check_output([NATIVE,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
output=Path(os.environ.get('RV_FILTER_PTY_OBSERVATIONS','/tmp/rust-vim-filter-pty.json'));observations=[];failures=[]
cases=[('upper','2,3!tr a-z A-Z',b'  aaa\nBB\nCCC\nddd\n'),('shrink','2,3!head -n 1',b'  aaa\nbb\nddd\n'),('empty','%!true',b'X\n'),('exit7','2,3!printf partial; exit 7',b'  aaa\nartial\nddd\n'),('interrupt',None,b'  aaa\nartial\nddd\n')]
def run(case,command,expected,native):
 with tempfile.TemporaryDirectory(prefix='rust-vim-filter-pty-') as directory:
  root=Path(directory);target=root/'body';target.write_bytes(b'  aaa\nbbb\nccc\nddd\n');ready=root/'ready'
  if case=='interrupt':
   child=root/'child.py';child.write_text('import os,signal,time,sys\nfrom pathlib import Path\nsignal.signal(signal.SIGINT,signal.SIG_DFL)\nsys.stdout.write("partial");sys.stdout.flush()\nPath('+repr(str(ready))+').write_text("ready")\ntime.sleep(30)\n');command='2,3!/usr/bin/python3 '+str(child)
  elif case!='exit7':command+='; : > '+str(ready)
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
  def own_terminal():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
  args=([NATIVE,'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(ROOT/'target/debug/rust-vim'),'-u','NONE'])+[str(target)]
  proc=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,preexec_fn=own_terminal,env={**os.environ,'TERM':'xterm-256color','SHELL':'/bin/sh'});raw=bytearray()
  def wait(predicate):
   end=time.monotonic()+10
   while not predicate():
    if proc.poll() is not None:
     assert predicate(),(case,native,proc.poll(),bytes(raw[-3000:]))
     return
    assert time.monotonic()<end,(case,native,proc.poll(),bytes(raw[-3000:]))
    if select.select([master],[],[],.02)[0]:raw.extend(os.read(master,65536))
  def pump_for(duration):
   end=time.monotonic()+duration
   while time.monotonic()<end:
    if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:raw.extend(os.read(master,65536))
  try:
   wait(lambda:b'aaa' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw));os.write(master,(':'+command+'\r').encode())
   if case=='interrupt':wait(ready.exists);os.write(master,b'\x03')
   if case in ('exit7','interrupt'):
    wait(lambda:b'Press ENTER or type command to continue' in raw)
    assert (b'shell returned 7' if case=='exit7' else b'Command terminated') in raw
    os.write(master,b'\r')
   else:wait(ready.exists)
   pump_for(.2)
   if case=='empty':os.write(master,b'iX');pump_for(.1);os.write(master,b'\x1b');pump_for(.16);os.write(master,b':wq\r')
   else:os.write(master,b'x:wq\r')
   wait(lambda:proc.poll() is not None)
   result={'exit':proc.wait(),'saved':list(target.read_bytes()),'termios_restored':termios.tcgetattr(slave)==before,'raw':list(raw)}
   assert result['exit']==0 and bytes(result['saved'])==expected and result['termios_restored'],result
   return result
  except Exception as error:
   return {'error':str(error),'exit':proc.poll(),'saved':list(target.read_bytes()),'termios_restored':termios.tcgetattr(slave)==before,'raw':list(raw)}
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for case,command,expected in cases:
 item={'case':case,'command':command,'expected':list(expected)};observations.append(item)
 try:item['native']=run(case,command,expected,True);item['rust']=run(case,command,expected,False)
 finally:output.write_text(json.dumps(observations))
 if any('error' in item[who] for who in ['native','rust']):failures.append(item)
 print('filter actual pty',case,'failures',len(failures),flush=True)
assert not failures,[row['case'] for row in failures]
