#!/usr/bin/env python3
"""filename置換を実PTYのshell argv・edit・保存・端末復元で比較する。"""
import fcntl,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
output=Path('/tmp/rust-vim-filename-substitution-pty.json');rows=[]
cases=[('shell',b'foo.foo.txt','%:s/foo/X/:t:S',b'X.foo.txt'),('shell',b'foo.foo.txt','%:gs/foo/X/:t:S',b'X.X.txt'),('shell',b'foo words.txt','%:s/foo/X/:p:t:S',b'X words.txt'),('shell',b'\xff.foo','%:s/foo/X/:t:S',b'\xff.X'),('shell',b'foo.txt','%:s/foo/日本/:t:S','日本.txt'.encode()),('shell',b'foo.txt','%:s/foo/X/:s/X/Y/:t:S',b'Y.txt'),('edit',b'foo.txt','%:s/foo/other/',b'other.txt'),('edit',b'foo.txt','%:s/foo/日本/:p','日本.txt'.encode())]
cases += [('shell',b'A\xc0\x80B.txt','%:t:s/$/X/:S',b'AX\xc0\x80B.txt'),('shell',b'A\xc0\x80B.txt','%:t:gs/$/X/:S',b'AX\xc0\x80B.txtX')]

cases += [('shell',b'foo.txt',r'%:s/\(/X/:t:S',b'foo.txt'),('shell',b'foo.txt',r'%:s/foo/other/:s/\(/X/:p:t:S',b'other.txt'),('shell',b'foo.txt','%:s日foo日X日','foo.txt:s日foo日X日'.encode()),('edit',b'foo.txt',r'%:s/foo/other/:s/\(/X/',b'other.txt'),('edit',b'foo.txt','%:s日foo日X日','foo.txt:s日foo日X日'.encode())]

cases += [('shell7',b'foo.txt',r'%:s/\(/X/:t:S',b'foo.txt'),('quit',b'foo.txt',r'%:s/foo/other/:s/\(/X/',b'other.txt')]

def run(native,kind,name,token,expected):
 with tempfile.TemporaryDirectory(prefix='rust-vim-filename-substitution-pty-') as directory:
  base=Path(directory);target=base/os.fsdecode(name);target.write_bytes(b'abcdef\n');changed=base/os.fsdecode(expected)
  if kind=='edit':changed.write_bytes(b'target\n')
  state=base/'child.json';child=base/'child.py';child.write_text('import os,json,sys\nfrom pathlib import Path\nPath('+repr(str(state))+').write_text(json.dumps({"tty":[os.isatty(i) for i in range(3)],"args":[list(os.fsencode(a)) for a in sys.argv[1:]]}))\n')
  if kind=='shell7':child.write_text(child.read_text()+'raise SystemExit(7)\n')
  diagnostic=r'\(' in token
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave);raw=bytearray()
  def own_terminal():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
  args=([vim,'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(ROOT/'target/debug/rust-vim'),'-u','NONE'])+[str(target)]
  proc=subprocess.Popen(args,cwd=base,stdin=slave,stdout=slave,stderr=slave,preexec_fn=own_terminal,env={**os.environ,'TERM':'xterm-256color','SHELL':'/bin/sh'})
  def first_line():
   screen=json.loads(subprocess.check_output([str(ROOT/'target/debug/examples/command-screen'),'--full'],input=bytes(raw)))
   return ''.join(screen['grid'][0])
  def wait(test):
   end=time.monotonic()+10
   while not test():
    if proc.poll() is not None:
     assert test(),(native,kind,token,bytes(raw[-2000:]))
     return
    assert time.monotonic()<end,(native,kind,token,bytes(raw[-2000:]))
    if select.select([master],[],[],.02)[0]:raw.extend(os.read(master,65536))
  try:
   wait(lambda:b'abcdef' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw))
   if kind.startswith('shell'):
    os.write(master,(':!/usr/bin/python3 '+str(child)+' '+token+'\r').encode());wait(lambda:b'Press ENTER or type command to continue' in raw)
    if kind=='shell7':assert b'shell returned 7' in raw
    child_state=json.loads(state.read_text());assert child_state=={'tty':[True]*3,'args':[list(expected)]},child_state
    if diagnostic:
     os.write(master,b'\r');wait(lambda:(b'E54' if native else '括弧が閉じられていません'.encode()) in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw));os.write(master,b'iQ\x1b:wq\r')
    else:os.write(master,b'\riQ\x1b:wq\r')
    saved=target;expect=b'Qabcdef\n'
   elif kind=='quit':
    os.write(master,(':wq '+token+'\r').encode())
    wait(lambda:(b'Press ENTER or type command to continue' if native else 'Enterで終了'.encode()) in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw))
    assert proc.poll() is None and changed.read_bytes()==b'abcdef\n'
    os.write(master,b'\r');saved=changed;expect=b'abcdef\n';child_state=None
   else:
    os.write(master,(':edit '+token+'\r').encode());wait(lambda:first_line().startswith('target'))
    if diagnostic:
     wait(lambda:(b'E54' if native else '括弧が閉じられていません'.encode()) in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw));os.write(master,b'\r')
    os.write(master,b'iQ\x1b:wq\r');saved=changed;expect=b'Qtarget\n';child_state=None
   wait(lambda:proc.poll() is not None)
   row={'exit':proc.wait(),'saved':list(saved.read_bytes()),'original':list(target.read_bytes()),'child':child_state,'termios_restored':termios.tcgetattr(slave)==before,'raw':list(raw)}
   assert row['exit']==0 and row['saved']==list(expect) and row['termios_restored'],row
   if kind in ('edit','quit'):assert target.read_bytes()==b'abcdef\n'
   return row
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for kind,name,token,expected in cases:
 row={'kind':kind,'name':list(name),'token':token,'expected':list(expected)};rows.append(row)
 try:
  row['native']=run(True,kind,name,token,expected);row['rust']=run(False,kind,name,token,expected)
  assert {k:v for k,v in row['native'].items() if k!='raw'}=={k:v for k,v in row['rust'].items() if k!='raw'}
  print('filename substitution pty',kind,token,'matched',flush=True)
 finally:output.write_text(json.dumps(rows,ensure_ascii=False,indent=2))
