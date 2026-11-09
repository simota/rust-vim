#!/usr/bin/env python3
"""無名バッファのshell filenameを実端末・子argv・保存byteへ比較する。"""
import fcntl,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
output=Path(os.environ.get('RV_UNNAMED_SHELL_PTY_OBSERVATIONS','/tmp/rust-vim-unnamed-shell-pty.json'));rows=[]
cases=[('%:p:h',False,True),('#1:p:h',False,True),('%:p:h:h',False,True),('%:p:h:S',True,True),('%:p',False,False)]
def run(native,token,spaces,valid):
 with tempfile.TemporaryDirectory(prefix='rust-vim-unnamed-shell-') as directory:
  base=Path(directory);cwd=base/('two words!' if spaces else 'work');cwd.mkdir();saved=base/'saved';state=base/'child.json';child=base/'child.py'
  child.write_text('import os,json,sys\nfrom pathlib import Path\nPath('+repr(str(state))+').write_text(json.dumps({"tty":[os.isatty(i) for i in range(3)],"args":[list(os.fsencode(a)) for a in sys.argv[1:]]}))\n')
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave);raw=bytearray()
  def own_terminal():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
  args=[vim,'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(ROOT/'target/debug/rust-vim'),'-u','NONE']
  proc=subprocess.Popen(args,cwd=cwd,stdin=slave,stdout=slave,stderr=slave,preexec_fn=own_terminal,env={**os.environ,'TERM':'xterm-256color','SHELL':'/bin/sh'})
  def pump(seconds):
   end=time.monotonic()+seconds
   while time.monotonic()<end:
    if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:raw.extend(os.read(master,65536))
  def wait(test):
   end=time.monotonic()+10
   while not test():
    if proc.poll() is not None:
     assert test(),(native,token,bytes(raw[-2000:]))
     return
    assert time.monotonic()<end,(native,token,bytes(raw[-2000:]));pump(.02)
  try:
   wait(lambda:b'~' in raw);os.write(master,(':!/usr/bin/python3 '+str(child)+' '+token+'\r').encode())
   if valid:
    wait(lambda:b'Press ENTER or type command to continue' in raw)
    child_state=json.loads(state.read_text());expected=base if token.endswith(':h:h') else cwd
    assert child_state=={'tty':[True]*3,'args':[list(os.fsencode(expected))]},child_state
   else:
    wait(lambda:(b'E499' if native else b':p:h') in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw));pump(.1);assert not state.exists();child_state=None
   os.write(master,b'\riQ\x1b:wq '+os.fsencode(saved)+b'\r');wait(lambda:proc.poll() is not None)
   row={'exit':proc.wait(),'saved':list(saved.read_bytes()),'child':child_state,'termios_restored':termios.tcgetattr(slave)==before,'raw':list(raw)}
   assert row['exit']==0 and row['saved']==list(b'Q\n') and row['termios_restored'],row
   return row
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for token,spaces,valid in cases:
 row={'token':token,'spaces':spaces,'valid':valid};rows.append(row)
 try:
  row['native']=run(True,token,spaces,valid);row['rust']=run(False,token,spaces,valid)
  # The temporary directory is independent; each child argv was checked locally.
  assert bool(row['native']['child'])==bool(row['rust']['child'])
  print('unnamed shell pty',token,'matched',flush=True)
 finally:output.write_text(json.dumps(rows,ensure_ascii=False,indent=2))
