#!/usr/bin/env python3
"""binaryと++editを実Mainの保存byte/EOF/BOMとtermiosで48件比較する。"""
import fcntl,itertools,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];rows=[];output=Path('/tmp/rust-vim-binary-pty.json')
profiles={'bom':b'\xef\xbb\xbfA\n','crlf':b'A\r\n','noeol':b'A','nul':b'A\0B\n'}
def run(kind,profile,flag,local,native):
 result={'kind':kind,'profile':profile,'flag':flag,'local':local,'native':native};raw=bytearray()
 with tempfile.TemporaryDirectory(prefix='rv-binary-pty-') as d:
  root=Path(d);body=root/'body';other=root/'other';initial=b'base\nsecond\n';body.write_bytes(initial);data=profiles[profile];other.write_bytes(data)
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
   os.write(master,(':'+setup+' | setlocal '+('bin' if local else 'nobin')+'\r').encode());pump(.15)
   command='read ++'+flag+' ++edit'+(' '+str(other) if kind=='file' else ' !cat '+str(other))
   os.write(master,(':'+command+'\r').encode());pump(1.2);os.write(master,b':wq!\r');wait(lambda:proc.poll() is not None)
   effective=local if kind=='pipe' else flag=='bin'
   text=data.removesuffix(b'\n')
   if profile=='crlf' and not effective:text=text.removesuffix(b'\r')
   if profile=='bom' and not effective and kind!='pipe':text=text.removeprefix(b'\xef\xbb\xbf')
   newline=b'\r\n' if profile=='crlf' and kind!='pipe' and not effective else b'\n'
   expected=newline.join([b'base',text,b'second'])
   if kind=='pipe' or profile!='noeol':expected+=newline
   if profile=='bom' and kind!='pipe' and not effective:expected=b'\xef\xbb\xbf'+expected
   result.update(exit=proc.wait(),body=list(body.read_bytes()),other=list(other.read_bytes()),expected=list(expected),restored=termios.tcgetattr(slave)==before)
   assert result['exit']==0 and result['restored'] and body.read_bytes()==expected and other.read_bytes()==data,result
   return result
  except Exception as error:result['error']=str(error);raise
  finally:
   result['raw']=list(raw);Path('/tmp/rust-vim-binary-pty-last.json').write_text(json.dumps(result,indent=2))
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for kind,profile,flag,local in itertools.product(['file','tempfile','pipe'],profiles,['bin','nobin'],[False,True]):
 row={'kind':kind,'profile':profile,'flag':flag,'local':local};rows.append(row)
 try:
  row['native']=run(kind,profile,flag,local,True);row['rust']=run(kind,profile,flag,local,False)
  assert all(row['native'][k]==row['rust'][k] for k in ['body','other','expected','restored'])
 finally:output.write_text(json.dumps(rows,indent=2))
 print(kind,profile,flag,local,'PTY default saving and termios matched',flush=True)
assert len(rows)==48
