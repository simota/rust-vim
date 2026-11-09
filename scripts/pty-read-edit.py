#!/usr/bin/env python3
"""++editのfile/tempfile/pipeを実Mainの既定保存encoding/EOF/BOMで比較する。"""
import fcntl,itertools,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];rows=[];output=Path('/tmp/rust-vim-read-edit-pty.json')
profiles={'latin':(b'\xff','latin1','unix'),'bom':(b'\xef\xbb\xbfA\n','utf-8','unix'),'mac':(b'A\rB','utf-8','mac'),'empty-bom':(b'\xef\xbb\xbf','utf-8','unix')}
def run(kind,profile,read_edit,native):
 result={'kind':kind,'profile':profile,'read_edit':read_edit,'native':native};raw=bytearray()
 with tempfile.TemporaryDirectory(prefix='rv-read-edit-pty-') as d:
  root=Path(d);body=root/'body';other=root/'other';initial=b'base\nsecond\n';body.write_bytes(initial);data,encoding,ff=profiles[profile];other.write_bytes(data)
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
   command='read'+(' ++edit' if read_edit else '')+' ++enc='+encoding+' ++ff='+ff+(' '+str(other) if kind=='file' else ' !cat '+str(other))
   os.write(master,(':'+command+'\r').encode());pump(1.2);os.write(master,b':wq!\r');wait(lambda:proc.poll() is not None)
   if kind=='pipe':expected=b'base\n'+data.removesuffix(b'\n')+b'\nsecond\n'
   elif profile=='latin':expected=b'base\n\xff\nsecond' if read_edit else b'base\n\xc3\xbf\nsecond\n'
   elif profile=='mac':expected=b'base\rA\rB\rsecond' if read_edit else b'base\nA\nB\nsecond\n'
   else:
    expected=(b'\xef\xbb\xbf' if read_edit else b'')+(b'base\nA\nsecond\n' if profile=='bom' else initial)
   result.update(exit=proc.wait(),body=list(body.read_bytes()),other=list(other.read_bytes()),expected=list(expected),restored=termios.tcgetattr(slave)==before)
   assert result['exit']==0 and result['restored'] and body.read_bytes()==expected and other.read_bytes()==data,result
   return result
  except Exception as error:result['error']=str(error);raise
  finally:
   result['raw']=list(raw);Path('/tmp/rust-vim-read-edit-pty-last.json').write_text(json.dumps(result,indent=2))
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for kind,profile,read_edit in itertools.product(['file','tempfile','pipe'],profiles,[False,True]):
 row={'kind':kind,'profile':profile,'read_edit':read_edit};rows.append(row)
 try:
  row['native']=run(kind,profile,read_edit,True);row['rust']=run(kind,profile,read_edit,False)
  assert all(row['native'][k]==row['rust'][k] for k in ['body','other','expected','restored'])
 finally:output.write_text(json.dumps(rows,indent=2))
 print(kind,profile,read_edit,'PTY default saving and termios matched',flush=True)
assert len(rows)==24
