#!/usr/bin/env python3
"""silentマッピングの表示済みfooter全80セルとcursorを固定Nativeへ比較する。"""
from pty_screen import wait_for_initial_line
import fcntl,json,os,pty,select,shutil,signal,struct,subprocess,tempfile,termios,time
from pathlib import Path
CASES=[
 ('normal','nmap Q :SILENT|cmap <silent> R <BS><BS>',False),
 ('silent','nmap <silent> Q :SILENT|cmap <silent> R <BS><BS>',False),
 ('nested','nmap W :SILENT|nmap <silent> Q W|cmap <silent> R <BS><BS>',False),
 ('local','nmap Q x|nmap <buffer> <silent> Q :SILENT|cmap <buffer> <silent> R <BS><BS>',False),
 ('macro','nmap <silent> Q @a|cmap <silent> R <BS><BS>',True),
 ('macro-tail','nmap <silent> Q @aX|cmap <silent> R <BS><BS>',True),
 ('unicode','nmap <silent> Q :日é|cmap <silent> R <BS><BS>',False),
 ('composing','nmap <silent> Q :á|cmap <silent> R <BS><BS>',False),
 ('c1','nmap <silent> Q :\u0080|cmap <silent> R <BS><BS>',False),
]
STEPS=[('mapped',b'Q'),('typed',b'X'),('backspace',b'\x7f'),('typed_y',b'Y'),('silent_delete',b'R'),('typed_z',b'Z')]
def run(native,setup,macro,clear_setup=True,resize=False,contents=None):
 with tempfile.TemporaryDirectory(prefix='rust-vim-silent-screen-') as d:
  if contents is None:
   contents = b':SILENT\nabcdef\n' if macro else b'abcdef\n'
  path=Path(d)/'input';path.write_bytes(contents)
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
  args=[shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE'] if native else ['target/debug/rust-vim']
  p=subprocess.Popen([*args,str(path)],stdin=slave,stdout=slave,stderr=slave,env={**os.environ,'TERM':'xterm-256color'});data=bytearray();rows=[]
  def pump(seconds):
   end=time.monotonic()+seconds
   while time.monotonic()<end:
    if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:data.extend(os.read(master,65536))
  def send(keys):
   for byte in keys:os.write(master,bytes([byte]));pump(.01)
  try:
   wait_for_initial_line(master,data,p,':SILENT' if macro else 'abcdef')
   if macro:send(b'"ay$j0')
   send(b':set ttimeout ttimeoutlen=20\r');send((':'+setup+'\r').encode());pump(.05)
   if clear_setup:
    send(b'\x0c');pump(.16)
    baseline=json.loads(subprocess.check_output(['target/debug/examples/command-screen'],input=bytes(data)))
    assert ''.join(baseline['footer']).strip()=='',('baseline',native,baseline)
   steps = [*STEPS[:-1], ('resize', b''), STEPS[-1]] if resize else STEPS
   for name,keys in steps:
    if name == 'resize':
     position = len(data)
     os.kill(p.pid,signal.SIGWINCH)
     deadline = time.monotonic() + 10
     while len(data) == position:
      assert time.monotonic() < deadline, ('resize',native,data[-1000:])
      pump(.02)
    send(keys);pump(.06)
    screen=json.loads(subprocess.check_output(['target/debug/examples/command-screen'],input=bytes(data)))
    rows.append({'stage':name,**screen})
   send(b'\x1b\x1b[0;0R' if native else b'\x1b');pump(.16);send(b':q!\r');end=time.monotonic()+10
   while p.poll() is None:assert time.monotonic()<end,(native,data[-1000:]);pump(.02)
   assert p.wait()==0 and termios.tcgetattr(slave)==before
   assert path.read_bytes() == contents
   return rows,list(data)
  finally:
   if p.poll() is None:p.kill();p.wait()
   os.close(master);os.close(slave)
if __name__=='__main__':
 assert subprocess.check_output([shutil.which('vim'),'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
 out=[];failures=[];path=Path(os.environ.get('RV_SILENT_SCREEN_OBSERVATIONS', '/tmp/rust-vim-silent-screen.json'))
 comparisons=[(name,setup,macro,clear,resize,None) for resize in [False,True] for clear in [True,False] for name,setup,macro in CASES]
 body_cases = [
  ('short-lines', '', b'z\n'),
  ('trailing-spaces', '', b'z    \n'),
  ('blank-lines', '', b'\n'),
  ('all-blank', '1d|', b'\n'),
  ('numbered-blank-lines', 'set number|', b'\n'),
  ('numbered-lines', 'set number|', b'z\n'),
  ('exact-width', '', b'q' * 80 + b'\n'),
  ('wrapped-lines', '', b'q' * 85 + b'\n'),
  ('wide-at-edge', '', ('q' * 78 + '界\n').encode()),
  ('wide-short', '', '界\n'.encode()),
 ]
 comparisons += [(name, prelude + CASES[0][1], False, True, True, b'abcdef\n' + line * 28)
                 for name, prelude, line in body_cases]
 for index,(name,setup,macro,clear,resize,contents) in enumerate(comparisons):
  native,native_raw=run(True,setup,macro,clear,resize,contents);rust,rust_raw=run(False,setup,macro,clear,resize,contents)
  item={'case':index,'name':name,'setup':setup,'macro_yank_setup':macro,'clear_setup':clear,'resize':resize,'native':native,'rust':rust,'native_raw':native_raw,'rust_raw':rust_raw};out.append(item)
  if native!=rust:failures.append(item)
  path.write_text(json.dumps({'observations':out,'failures':failures},ensure_ascii=False))
  print(index,name,'cleared' if clear else 'kept','resize' if resize else 'unchanged','matched' if native==rust else 'DIFFERENT',flush=True)
 assert len(out)==46 and not failures,[item['name'] for item in failures]
