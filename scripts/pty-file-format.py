#!/usr/bin/env python3
"""Mainの++ff要求、保存byte、shell子入力とtermios復元を比較する。"""
import fcntl,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];rows=[];output=Path('/tmp/rust-vim-file-format-pty.json')
cases=[('edit-dos',True),('edit-mac',True),('read-dos',True),('write-mac',True),('wq-dos',True),*[(mode,temp) for mode in ['shell-read','shell-write'] for temp in [True,False]]]
def run(kind,temporary,native):
 with tempfile.TemporaryDirectory(prefix='rust-vim-file-format-pty-') as d:
  root=Path(d);body=root/'body';other=root/'other';out=root/'out';got=root/'got';child=root/'child.py';initial=b'aaa\nbbb\n';body.write_bytes(initial);other.write_bytes(b'A\r\nB\n' if kind!='edit-mac' else b'A\nB\n')
  child.write_text('import sys\nfrom pathlib import Path\n'+('Path('+repr(str(got))+').write_bytes(sys.stdin.buffer.read())\n' if kind=='shell-write' else '')+'sys.stdout.buffer.write(b"A\\r\\nB\\n")\n')
  commands={'edit-dos':'edit! ++ff=dos '+str(other),'edit-mac':'edit! ++ff=mac '+str(other),'read-dos':'read ++ff=dos '+str(other),'write-mac':'write! ++ff=mac '+str(out),'wq-dos':'wq! ++ff=dos '+str(out),'shell-read':'read ++ff=dos !/usr/bin/python3 '+str(child),'shell-write':'write ++ff=dos !/usr/bin/python3 '+str(child)}
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
  def own():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
  args=([shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(ROOT/'target/debug/rust-vim'),'-u','NONE'])+[str(body)]
  proc=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,preexec_fn=own,env={**os.environ,'TERM':'xterm-256color','SHELL':'/bin/sh'});raw=bytearray()
  def pump(t):
   end=time.monotonic()+t
   while time.monotonic()<end:
    if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:raw.extend(os.read(master,65536))
  def wait(p):
   end=time.monotonic()+10
   while not p():
    if proc.poll() is not None:
     assert p(),(kind,native,proc.poll(),bytes(raw[-1000:]))
     return
    assert time.monotonic()<end,(kind,native,proc.poll(),bytes(raw[-1000:]));pump(.02)
  try:
   wait(lambda:b'aaa' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw));setup='set shell=/bin/sh '+('stmp' if temporary else 'nostmp')+(' nofixeol' if native else '');os.write(master,(':'+setup+'\r').encode());pump(.15)
   os.write(master,(':'+commands[kind]+'\r').encode())
   if kind=='shell-write':
    wait(got.exists);wait(lambda:b'Press ENTER or type command to continue' in raw);os.write(master,b'\r')
   if kind!='wq-dos':pump(.25);os.write(master,b':wq\r')
   wait(lambda:proc.poll() is not None)
   result={'exit':proc.wait(),'body':list(body.read_bytes()),'other':list(other.read_bytes()),'out':list(out.read_bytes()) if out.exists() else None,'child_input':list(got.read_bytes()) if got.exists() else None,'restored':termios.tcgetattr(slave)==before,'raw':list(raw)}
   assert result['exit']==0 and result['restored'],result
   if kind=='edit-dos':assert bytes(result['other'])==b'A\r\nB\r\n'
   elif kind=='edit-mac':assert bytes(result['other'])==b'A\nB\n'
   elif kind in ['read-dos','shell-read']:assert bytes(result['body'])==b'aaa\nA\nB\nbbb\n'
   elif kind=='wq-dos':assert bytes(result['out'])==b'aaa\r\nbbb\r\n'
   elif kind=='write-mac':assert bytes(result['out'])==b'aaa\rbbb\r'
   elif kind=='shell-write':assert bytes(result['child_input'])==(b'aaa\r\nbbb\r\n' if temporary else initial)
   return result
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for kind,temporary in cases:
 row={'kind':kind,'temporary':temporary};rows.append(row)
 for who,native in [('native',True),('rust',False)]:
  row[who]=run(kind,temporary,native);output.write_text(json.dumps(rows,indent=2))
 assert all(row['native'][k]==row['rust'][k] for k in ['body','other','out','child_input']),row['kind']
 print(kind,temporary,'Main bytes/child input/termios matched',flush=True)
assert len(rows)==9
