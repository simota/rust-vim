#!/usr/bin/env python3
"""Mainの強制UTF8列の描画byte・一文字削除・保存・端末復元をNativeへ照合。"""
import fcntl,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
units=[(b'\xe0\x80\x80',b'<00>'),(b'\xe0\x81\x81',b'A'),(b'\xf0\x80\x80\x80',b'<00>'),(b'\xed\xa0\x80',b'<d800>'),(b'\xf4\x90\x80\x80',b'\xf4\x90\x80\x80'),(b'\xf8\x88\x80\x80\x80',b'\xf8\x88\x80\x80\x80'),(b'\xfc\x84\x80\x80\x80\x80',b'\xfc\x84\x80\x80\x80\x80'),(b'\xfd\xbf\xbf\xbf\xbf\xbf',b'\xfd\xbf\xbf\xbf\xbf\xbf')]
rows=[];output=Path('/tmp/rust-vim-native-utf8-pty.json')
def run(unit,glyph,suffix,native):
 with tempfile.TemporaryDirectory(prefix='rust-vim-native-utf8-pty-') as directory:
  root=Path(directory);body=root/'body';body.write_bytes(b'base\n');other=root/'other';source=b'A'+unit+suffix+b'B\n';other.write_bytes(source)
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',12,40,0,0));original=termios.tcgetattr(slave)
  def own():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
  args=([shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(ROOT/'target/debug/rust-vim'),'-u','NONE'])+[str(body)]
  proc=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,preexec_fn=own,env={**os.environ,'TERM':'xterm-256color','SHELL':'/bin/sh'});trace=bytearray()
  def pump(duration):
   end=time.monotonic()+duration
   while time.monotonic()<end:
    if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:trace.extend(os.read(master,65536))
  def wait(predicate):
   end=time.monotonic()+10
   while not predicate():
    if proc.poll() is not None:
     assert predicate(),(native,unit,proc.poll(),bytes(trace[-1000:]))
     return
    assert time.monotonic()<end,(native,unit,proc.poll(),bytes(trace[-1000:]));pump(.02)
  try:
   wait(lambda:b'base' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',trace));trace.clear();os.write(master,(':edit! ++enc=utf-8 '+str(other)+'\r').encode());wait(lambda:glyph in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',trace));pump(.1)
   rendered=list(trace);os.write(master,b'0lx:wq\r');wait(lambda:proc.poll() is not None)
   result={'exit':proc.wait(),'restored':termios.tcgetattr(slave)==original,'body':list(body.read_bytes()),'other':list(other.read_bytes()),'glyph_seen':True,'rendered':rendered}
   assert result['exit']==0 and result['restored']
   assert result['body']==list(b'base\n') and result['other']==list(b'AB\n'),result
   return result
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for unit,glyph in units:
 for suffix in [b'', '\u0301'.encode()]:
  row={'unit':list(unit),'glyph':list(glyph),'suffix':list(suffix)};rows.append(row)
  for who,native in [('native',True),('rust',False)]:row[who]=run(unit,glyph,suffix,native);output.write_text(json.dumps(rows,indent=2))
  assert all(row['native'][k]==row['rust'][k] for k in ['body','other','exit','restored','glyph_seen'])
  print('Native UTF8 Main:',list(unit),bool(suffix),'glyph/whole-unit delete/bytes/termios matched',flush=True)
assert len(rows)==16
