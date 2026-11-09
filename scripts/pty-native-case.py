#!/usr/bin/env python3
"""不正byte捕捉とVisual小文字化の実端末保存/undo-redo/端末復元を比較する。"""
import fcntl,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
NATIVE=shutil.which('vim');assert subprocess.check_output([NATIVE,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[]
for value in [0x80,0xbf,0xc0,0xdf,0xe0,0xf5,0xfd,0xff]:
 for suffix in ['', 'u','u\x12']:cases.append(('capture',bytes([value])+b'\xcc\x81',r'%s/./[&]/g',suffix))
for unit in [b'\xe0\x81\x81',b'\xf0\x80\x81\x81',b'\xf8\x80\x80\x81\x81',b'\xfc\x80\x80\x80\x81\x81']:
 for command in ['normal! Vu','normal! 0lvu']:
  for suffix in ['', 'u','u\x12']:cases.append(('visual',unit,command,suffix))
rows=[];output=Path('target/native-case-pty.json')
def run(family,unit,command,suffix,native):
 with tempfile.TemporaryDirectory(prefix='rust-vim-native-utf8-regex-pty-') as directory:
  root=Path(directory);body=root/'body';body.write_bytes(b'base\n');other=root/'other';other.write_bytes(b'A'+unit+b'B\n')
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',12,40,0,0));original=termios.tcgetattr(slave)
  def own():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
  args=([NATIVE,'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(ROOT/'target/debug/rust-vim'),'-u','NONE'])+[str(body)]
  process=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,preexec_fn=own,env={**os.environ,'TERM':'xterm-256color','SHELL':'/bin/sh'});trace=bytearray()
  def pump(duration):
   end=time.monotonic()+duration
   while time.monotonic()<end:
    if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:trace.extend(os.read(master,65536))
  def wait(predicate):
   end=time.monotonic()+10
   while not predicate():
    if process.poll() is not None:
     assert predicate(),(native,unit,command,process.poll(),bytes(trace[-1000:]))
     return
    assert time.monotonic()<end,(native,unit,command,process.poll(),bytes(trace[-1000:]));pump(.02)
  try:
   clean=lambda:re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',trace)
   wait(lambda:b'base' in clean());trace.clear()
   load=(':set nostmp\r:read !cat ' if family=='capture' else ':edit! ++enc=utf-8 ++ff=unix ')+str(other)+'\r'
   os.write(master,load.encode());wait(lambda:b'B' in clean());pump(.1)
   os.write(master,(':'+command+'\r'+suffix+':wq\r').encode());wait(lambda:process.poll() is not None)
   result={'exit':process.wait(),'restored':termios.tcgetattr(slave)==original,'body':list(body.read_bytes()),'other':list(other.read_bytes())}
   assert result['exit']==0 and result['restored'],result
   return result
  finally:
   if process.poll() is None:process.kill();process.wait()
   os.close(master);os.close(slave)
for family,unit,command,suffix in cases:
 row={'family':family,'unit':list(unit),'command':command,'suffix':suffix};rows.append(row)
 for who,native in [('native',True),('rust',False)]:
  row[who]=run(family,unit,command,suffix,native)
  output.write_text(json.dumps(rows,indent=2))
 assert row['native']==row['rust'],row
 print('Native case PTY:',family,list(unit),command,repr(suffix),'saved bytes/termios matched',flush=True)
assert len(rows)==48
