#!/usr/bin/env python3
"""++badのedit/read/tempfile/pipeを実Mainと固定Nativeで比較する。"""
import fcntl,itertools,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];rows=[];output=Path('/tmp/rust-vim-file-bad-pty.json')
def run(kind,encoding,bad,native):
 result={'native':native,'kind':kind,'encoding':encoding,'bad':bad};raw=bytearray()
 with tempfile.TemporaryDirectory(prefix='rv-file-bad-pty-') as d:
  root=Path(d);body=root/'body';other=root/'other';out=root/'out'
  initial=b'base\nsecond\n';data=b'A\x80B\n';body.write_bytes(initial);other.write_bytes(data)
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
  def own():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
  args=([shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(ROOT/'target/debug/rust-vim'),'-u','NONE'])+[str(body)]
  proc=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,preexec_fn=own,env={**os.environ,'TERM':'xterm-256color','SHELL':'/bin/sh'})
  def pump(t):
   end=time.monotonic()+t
   while time.monotonic()<end:
    if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:raw.extend(os.read(master,65536))
  def wait(predicate):
   end=time.monotonic()+10
   while not predicate():
    if proc.poll() is not None:
     assert predicate(),(result,bytes(raw[-1200:]))
     return
    assert time.monotonic()<end,(result,bytes(raw[-1200:]));pump(.02)
  try:
   wait(lambda:b'base' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw))
   setup='set shell=/bin/sh '+('nostmp' if kind=='pipe' else 'stmp')+(' nofixeol fileencodings=utf-8,cp932,euc-jp,latin1' if native else '')
   os.write(master,(':'+setup+'\r').encode());pump(.15)
   suffix=' ++enc='+encoding+' ++bad='+bad
   command=('edit!' if kind=='edit' else 'read')+suffix+(' !cat '+str(other) if kind in ['tempfile','pipe'] else ' '+str(other))
   os.write(master,(':'+command+'\r').encode());pump(1.2)
   os.write(master,(':write! ++enc=utf-8 ++bad=X '+str(out)+'\r').encode());wait(out.exists);pump(.15)
   os.write(master,b':q!\r');wait(lambda:proc.poll() is not None)
   payload=data if kind=='pipe' or bad=='keep' and encoding!='euc-jp' else b'A\xc2\x80B\n' if encoding=='euc-jp' else b'AB\n' if bad=='drop' else b'AXB\n'
   expected=payload if kind=='edit' else b'base\n'+payload+b'second\n'
   result.update(exit=proc.wait(),body=list(body.read_bytes()),other=list(other.read_bytes()),saved=list(out.read_bytes()),expected=list(expected),restored=termios.tcgetattr(slave)==before)
   assert result['exit']==0 and result['restored'] and bytes(result['saved'])==expected and bytes(result['body'])==initial and bytes(result['other'])==data,result
   return result
  except Exception as error:
   result['error']=str(error);raise
  finally:
   result['raw']=list(raw)
   Path('/tmp/rust-vim-file-bad-pty-last.json').write_text(json.dumps(result,indent=2))
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for kind,encoding,bad in itertools.product(['edit','read','tempfile','pipe'],['utf-8','cp932','euc-jp'],['keep','drop','X']):
 row={'kind':kind,'encoding':encoding,'bad':bad};rows.append(row)
 try:
  row['native']=run(kind,encoding,bad,True);row['rust']=run(kind,encoding,bad,False)
  assert all(row['native'][k]==row['rust'][k] for k in ['body','other','saved','expected','restored'])
 finally:output.write_text(json.dumps(rows,indent=2))
 print(kind,encoding,bad,'PTY saved bytes and termios matched',flush=True)
assert len(rows)==36
