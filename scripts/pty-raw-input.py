#!/usr/bin/env python3
"""Raw descriptorのcooked child前後の所有・read・復元をNativeへ比較する。"""
import fcntl,json,os,pty,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
vim=os.environ.get('RV_REFERENCE_VIM',shutil.which('vim'));assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
output=Path(os.environ.get('RV_RAW_INPUT_OBSERVATIONS','/tmp/rust-vim-raw-input-pty.json'));observations=[]
def run(native,redirected,status):
 with tempfile.TemporaryDirectory(prefix='rust-vim-raw-input-') as directory:
  root=Path(directory);child=root/'child.py';child.write_text('''import os,sys,termios,json
from pathlib import Path
root=Path(sys.argv[1]);private=int(sys.argv[3]);tty=[os.isatty(fd) for fd in (0,1,2)]
inherited=False
if private>=0:
 try:inherited=os.fstat(private).st_rdev==os.fstat(2).st_rdev and os.isatty(private)
 except OSError:pass
target=0 if tty[0] else 2
attrs=termios.tcgetattr(target)
info={"tty":tty,"canonical":bool(attrs[3]&termios.ICANON),"echo":bool(attrs[3]&termios.ECHO),"device":os.fstat(0).st_rdev,"private_inherited":inherited}
(root/'child-ready').write_text('ready')
info['read']=list(sys.stdin.buffer.readline())
attrs[3]&=~termios.ECHO;attrs[1]^=termios.OPOST;termios.tcsetattr(target,termios.TCSANOW,attrs)
(root/'child.json').write_text(json.dumps(info))
sys.exit(int(sys.argv[2]))
''')
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave);device=os.fstat(slave).st_rdev;raw=bytearray()
  if native:
   # Native reads redirected text with '-' before caching terminal attributes.
   # It then replaces stdin with the tty; redirect the shell back to /dev/null
   # so the child's inherited descriptors equal the Root fallback case.
   quote=lambda s:"'"+str(s).replace("'","''")+"'";script=root/'commands.vim'
   script.write_text('call writefile(["ready"],'+quote(root/'ready')+')\nlet first=char2nr(getcharstr())\nsilent! !python3 '+str(child)+' '+str(root)+' '+str(status)+' -1'+(' < /dev/null' if redirected else '')+'\nlet failed=v:shell_error!=0\ncall writefile(["ready"],'+quote(root/'parent-ready')+')\nlet second=char2nr(getcharstr())\ncall writefile([json_encode({"first":first,"second":second,"callback_error":failed})],'+quote(root/'parent.json')+')\nqa!\n')
   args=[vim,'-Nu','NONE','-N','-n','-i','NONE','-v','-S',str(script)]+(['-'] if redirected else [])
  else:args=['target/debug/examples/raw-input-driver',str(root),str(child),str(status)]
  def own_terminal():os.setsid();fcntl.ioctl(1,termios.TIOCSCTTY,0)
  proc=subprocess.Popen(args,stdin=subprocess.DEVNULL if redirected else slave,stdout=slave,stderr=slave,preexec_fn=own_terminal,env={**os.environ,'TERM':'xterm-256color'});acked=False
  def pump():
   nonlocal acked
   if select.select([master],[],[],.01)[0]:raw.extend(os.read(master,65536))
   if b'Press ENTER or type command to continue' in raw and not acked:os.write(master,b'\r');acked=True
  def wait(path):
   end=time.monotonic()+10
   while not path.exists():assert proc.poll() is None and time.monotonic()<end,(native,redirected,status,bytes(raw[-1500:]));pump()
  try:
   wait(root/'ready');end=time.monotonic()+10
   while termios.tcgetattr(slave)[3]&termios.ICANON:assert time.monotonic()<end;pump()
   raw_before=termios.tcgetattr(slave);os.write(master,b'P');wait(root/'child-ready')
   if not redirected:os.write(master,b'payload\r')
   wait(root/'parent-ready');end=time.monotonic()+10
   while termios.tcgetattr(slave)[3]&termios.ICANON:assert time.monotonic()<end;pump()
   raw_restored=termios.tcgetattr(slave)==raw_before
   os.write(master,b'Q');end=time.monotonic()+10
   while proc.poll() is None:assert time.monotonic()<end;(pump())
   result={'exit':proc.wait(),'parent':json.loads((root/'parent.json').read_text()),'child':json.loads((root/'child.json').read_text()),'termios_restored':termios.tcgetattr(slave)==before,'raw_restored':raw_restored,'raw':list(raw)}
   result['child']['same_input_device']=result['child'].pop('device')==(os.stat(os.devnull).st_rdev if redirected else device)
   assert result['exit']==0 and result['termios_restored'],result
   assert result['parent']['first']==80 and result['parent']['second']==81 and bool(result['parent']['callback_error'])==bool(status),result
   assert result['child']['tty']==[not redirected,True,True] and result['child']['canonical'] and result['child']['echo'] and result['child']['same_input_device'] and not result['child']['private_inherited'],result
   assert result['child']['read']==([] if redirected else list(b'payload\n')),result
   if not native:assert result['raw_restored'],result
   return result
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for redirected in [False,True]:
 for status in [0,7]:
  row={'redirected':redirected,'status':status};observations.append(row)
  try:
   row['native']=run(True,redirected,status);row['rust']=run(False,redirected,status)
   assert row['native']['child']==row['rust']['child'],row
   print('raw input handoff',redirected,status,'matched',flush=True)
  finally:output.write_text(json.dumps(observations,indent=2))
print('Raw input: inherited child and parent resume/termios matched',len(observations))
