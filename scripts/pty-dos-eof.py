#!/usr/bin/env python3
"""DOS Ctrl-Z EOFをMainの32実PTYで保存byte/元file/termiosへ照合する。"""
import fcntl,itertools,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];rows=[];output=Path('/tmp/rust-vim-dos-eof-pty.json')
profiles={'tail':b'A\r\n\x1a','solo':b'\x1a','bom':b'\xef\xbb\xbf\x1a','same-line':b'A\x1a'}
def run(kind,profile,binary,native):
 result={'kind':kind,'profile':profile,'binary':binary,'native':native};raw=bytearray()
 with tempfile.TemporaryDirectory(prefix='rv-dos-eof-pty-') as d:
  root=Path(d);body=root/'body';other=root/'other';initial=b'base\nsecond\n';body.write_bytes(initial);data=profiles[profile];other.write_bytes(data);saved=root/'saved'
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
   os.write(master,(':'+setup+' | setlocal '+('bin' if binary else 'nobin')+'\r').encode());pump(.15)
   command=('edit!' if kind=='edit' else 'read')+' ++'+('bin' if binary else 'nobin')+' ++edit ++enc=utf-8 ++ff=dos'+(' '+str(other) if kind in ['file','edit'] else ' !cat '+str(other))
   os.write(master,(':'+command+'\r').encode());pump(1.2);os.write(master,(':wq! ++enc=utf-8 '+str(saved)+'\r').encode());wait(lambda:proc.poll() is not None)
   if kind=='pipe':
    payload=(b'A\r\n\x1a' if binary else b'A\n\x1a') if profile=='tail' else data
    expected=b'\n'.join([b'base',*payload.split(b'\n'),b'second'])+b'\n'
   else:
    payload=({'tail':b'A\n\x1a','solo':b'\x1a','bom':b'\xef\xbb\xbf\x1a','same-line':b'A\x1a'} if binary else {'tail':b'A','solo':None,'bom':None,'same-line':b'A\x1a'})[profile]
    newline=b'\n' if binary else b'\r\n'
    eof=(not binary and profile!='same-line')
    bom=(not binary and profile=='bom')
    if kind=='edit':
     expected=b'' if payload is None else newline.join(payload.split(b'\n'))+(newline if eof else b'')
    else:
     expected=newline.join([b'base',*(payload.split(b'\n') if payload is not None else []),b'second'])+(newline if eof else b'')
    if bom:expected=b'\xef\xbb\xbf'+expected
   result.update(exit=proc.wait(),saved=list(saved.read_bytes()),body=list(body.read_bytes()),other=list(other.read_bytes()),expected=list(expected),restored=termios.tcgetattr(slave)==before)
   assert result['exit']==0 and result['restored'] and saved.read_bytes()==expected and body.read_bytes()==initial and other.read_bytes()==data,result
   return result
  except Exception as error:result['error']=str(error);raise
  finally:
   result['raw']=list(raw);Path('/tmp/rust-vim-dos-eof-pty-last.json').write_text(json.dumps(result,indent=2))
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for kind,profile,binary in itertools.product(['file','edit','tempfile','pipe'],profiles,[False,True]):
 row={'kind':kind,'profile':profile,'binary':binary};rows.append(row)
 try:
  row['native']=run(kind,profile,binary,True);row['rust']=run(kind,profile,binary,False)
  assert all(row['native'][k]==row['rust'][k] for k in ['saved','body','other','expected','restored'])
 finally:output.write_text(json.dumps(rows,indent=2))
 print(kind,profile,binary,'PTY default saving and termios matched',flush=True)
assert len(rows)==32
