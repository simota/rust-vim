#!/usr/bin/env python3
"""Named Japanese codecを32実PTYでfile/tempfile/pipe・保存byte・termiosへ照合する。"""
import fcntl,itertools,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];rows=[];output=Path('/tmp/rust-vim-japanese-codec-pty.json')
profiles=[('sjis',b'\\~\x81\x60\x81\x91\n','¥‾〜¢'.encode()),('8bit-ms932',b'\xf0\x40\x81\x60\n','\ue000～'.encode()),('2byte-windows-31j',b'\x81\x60\x81','～'.encode()+b'\x81'),('ms932',b'',None)]
def run(kind,profile,binary,native):
 name,data,decoded=profile;result={'kind':kind,'encoding':name,'binary':binary,'native':native};raw=bytearray()
 with tempfile.TemporaryDirectory(prefix='rv-japanese-pty-') as d:
  root=Path(d);body=root/'body';initial=b'\xef\xbb\xbfbase\nlast\n';body.write_bytes(initial);other=root/'other';other.write_bytes(data);saved=root/'saved'
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
  def own():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
  args=([shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(ROOT/'target/debug/rust-vim'),'-u','NONE'])+[str(body)]
  proc=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,preexec_fn=own,env={**os.environ,'TERM':'xterm-256color','SHELL':'/bin/sh'})
  def pump(duration):
   end=time.monotonic()+duration
   while time.monotonic()<end:
    if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:raw.extend(os.read(master,65536))
  def wait(predicate):
   end=time.monotonic()+10
   while not predicate():
    if proc.poll() is not None:
     assert predicate(),(result,bytes(raw[-1500:]))
     return
    assert time.monotonic()<end,(result,bytes(raw[-1500:]));pump(.02)
  try:
   wait(lambda:b'base' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw))
   setup='set shell=/bin/sh '+('nostmp' if kind=='pipe' else 'stmp')+(' nofixeol fileencodings=utf-8,cp932,euc-jp,latin1' if native else '')
   os.write(master,(':'+setup+' | setlocal '+('nobin' if binary else 'bin')+'\r').encode());pump(.15)
   command=('edit!' if kind=='edit' else 'read')+' ++edit ++bad=keep ++enc='+name+' ++'+('bin' if binary else 'nobin')+' ++ff=unix'+(' '+str(other) if kind in ['file','edit'] else ' !cat '+str(other))
   os.write(master,(':'+command+'\r').encode());pump(1.2);os.write(master,(':wq! ++enc=utf-8 '+str(saved)+'\r').encode());wait(lambda:proc.poll() is not None)
   pipe=kind=='pipe';payload=data[:-1] if pipe and data.endswith(b'\n') else data if pipe and data else None if pipe else decoded
   ending=pipe or not data or data.endswith(b'\n')
   if kind=='edit':expected=(payload+(b'\n' if ending else b'')) if payload is not None else b''
   else:expected=b'\n'.join([b'base',*(payload.split(b'\n') if payload is not None else []),b'last'])+(b'\n' if ending else b'')
   if pipe and binary:expected=b'\xef\xbb\xbf'+expected
   result.update(exit=proc.wait(),saved=list(saved.read_bytes()),expected=list(expected),restored=termios.tcgetattr(slave)==before,source=list(body.read_bytes()),other=list(other.read_bytes()))
   assert result['exit']==0 and result['restored'] and saved.read_bytes()==expected and body.read_bytes()==initial and other.read_bytes()==data,result
   return result
  except Exception as error:result['error']=str(error);raise
  finally:
   result['raw']=list(raw);Path('/tmp/rust-vim-japanese-codec-pty-last.json').write_text(json.dumps(result,indent=2))
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for kind,profile,binary in itertools.product(['file','edit','tempfile','pipe'],profiles,[False,True]):
 row={'kind':kind,'encoding':profile[0],'binary':binary};rows.append(row)
 try:
  row['native']=run(kind,profile,binary,True);row['rust']=run(kind,profile,binary,False)
  assert all(row['native'][k]==row['rust'][k] for k in ['saved','expected','restored','source','other'])
 finally:output.write_text(json.dumps(rows,indent=2))
 print(kind,profile[0],binary,'Named codec Main bytes/termios matched',flush=True)
assert len(rows)==32
