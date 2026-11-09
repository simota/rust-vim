#!/usr/bin/env python3
"""Native UTF8の実端末読込・検索/捕捉置換・undo/redo・保存と端末復元を比較する。"""
import fcntl,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
NATIVE=shutil.which('vim');assert subprocess.check_output([NATIVE,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
units=[(b'\xe0\x81\x81',b'A'),(b'\xed\xa0\x80',b'<d800>'),(b'\xf4\x90\x80\x80',b'\xf4\x90\x80\x80'),(b'\xf8\x88\x80\x80\x80',b'\xf8\x88\x80\x80\x80'),(b'\xfc\x84\x80\x80\x80\x80',b'\xfc\x84\x80\x80\x80\x80'),(b'\xe0\x80\x80',b'<00>')]
commands=[r'%s/\(.\)/[\1]/g',r'%s/\(.*\)/\L&/',r'%s/.\@=./X/g']
rows=[];output=Path('/tmp/rust-vim-native-utf8-regex-pty.json')
def run(unit,glyph,command,suffix,native):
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
   wait(lambda:b'base' in clean());trace.clear();os.write(master,(':edit! ++enc=utf-8 ++ff=unix '+str(other)+'\r').encode());wait(lambda:glyph in clean());pump(.1)
   os.write(master,(':'+command+'\r'+suffix+':wq\r').encode());wait(lambda:process.poll() is not None)
   result={'exit':process.wait(),'restored':termios.tcgetattr(slave)==original,'body':list(body.read_bytes()),'other':list(other.read_bytes())}
   assert result['exit']==0 and result['restored'] and result['body']==list(b'base\n'),result
   return result
  finally:
   if process.poll() is None:process.kill();process.wait()
   os.close(master);os.close(slave)
for unit,glyph in units:
 for command in commands:
  for suffix in ['', 'u\x12']:
   row={'unit':list(unit),'command':command,'suffix':suffix};rows.append(row)
   for who,native in [('native',True),('rust',False)]:row[who]=run(unit,glyph,command,suffix,native);output.write_text(json.dumps(rows,indent=2))
   assert row['native']==row['rust'],row
   print('Native UTF8 regex PTY:',list(unit),command,repr(suffix),'saved bytes/termios matched',flush=True)
assert len(rows)==36
