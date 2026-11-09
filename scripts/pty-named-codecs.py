#!/usr/bin/env python3
"""任意codecを48実PTYで独立したbyte期待値とtermiosへ照合する。"""
import fcntl,itertools,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];rows=[];output=Path('/tmp/rust-vim-named-codec-pty.json')
profiles=[('not-a-codec', b'A\x80B\n', b'A\x80B', True, False), ('cp-932', b'', None, True, False), ('utf-16', b'\x00A\xd8=\xde\x00\x00\n', b'A\xf0\x9f\x98\x80', True, False), ('ucs-2le', b'\x00\xd8A\x00\n\x00', b'\xed\xa0\x80A', True, False), ('ucs-bom', b'\xef\xbb\xbfA\n', b'A', True, True), ('utf-16le', b'\xff\xfe', None, True, True)]
def run(kind,profile,binary,native):
 name,data,decoded,ending,bom=profile;result={'kind':kind,'encoding':name,'binary':binary,'native':native};raw=bytearray()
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
    status=proc.poll()
    if status is not None:
     assert predicate(),(result,bytes(raw[-1500:]))
     return
    assert time.monotonic()<end,(result,bytes(raw[-1500:]))
    pump(.02)
  try:
   wait(lambda:b'base' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw))
   setup='set shell=/bin/sh '+('nostmp' if kind=='pipe' else 'stmp')+(' nofixeol fileencodings=utf-8,cp932,euc-jp,latin1' if native else '')
   os.write(master,(':'+setup+' | setlocal '+('nobin' if binary else 'bin')+'\r').encode());pump(.15)
   command=('edit!' if kind=='edit' else 'read')+' ++edit ++bad=keep ++enc='+name+' ++'+('bin' if binary else 'nobin')+' ++ff=unix'+(' '+str(other) if kind in ['file','edit'] else ' !cat '+str(other))
   os.write(master,(':'+command+'\r').encode());pump(1.2);os.write(master,(':wq! ++enc=utf-8 '+str(saved)+'\r').encode());wait(lambda:proc.poll() is not None)
   pipe=kind=='pipe'
   if not pipe and binary and name=='ucs-bom':decoded=b'\xef\xbb\xbfA'
   if not pipe and binary and name=='utf-16le':decoded=b'\xef\xbb\xbf';ending=False
   payload=data[:-1] if pipe and data.endswith(b'\n') else data if pipe and data else None if pipe else decoded
   ending=pipe or ending
   if kind=='edit':expected=(payload+(b'\n' if ending else b'')) if payload is not None else b''
   else:expected=b'\n'.join([b'base',*(payload.split(b'\n') if payload is not None else []),b'last'])+(b'\n' if ending else b'')
   if (pipe and binary) or (not pipe and bom and not binary):expected=b'\xef\xbb\xbf'+expected
   result.update(exit=proc.wait(),saved=list(saved.read_bytes()),expected=list(expected),restored=termios.tcgetattr(slave)==before,source=list(body.read_bytes()),other=list(other.read_bytes()))
   assert result['exit']==0 and result['restored'] and saved.read_bytes()==expected and body.read_bytes()==initial and other.read_bytes()==data,result
   return result
  except Exception as error:result['error']=str(error);raise
  finally:
   result['raw']=list(raw);Path('/tmp/rust-vim-named-codec-pty-last.json').write_text(json.dumps(result,indent=2))
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for kind,profile,binary in itertools.product(['file','edit','tempfile','pipe'],profiles,[False,True]):
 row={'kind':kind,'encoding':profile[0],'binary':binary};rows.append(row)
 try:
  row['native']=run(kind,profile,binary,True);row['rust']=run(kind,profile,binary,False)
  assert all(row['native'][k]==row['rust'][k] for k in ['saved','expected','restored','source','other'])
 finally:output.write_text(json.dumps(rows,indent=2))
 print(kind,profile[0],binary,'Named/available/unavailable codec Main bytes/termios matched',flush=True)
assert len(rows)==48
