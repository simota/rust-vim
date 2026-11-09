#!/usr/bin/env python3
"""Latin1の表現不可/原byte/未完UTF8を64実PTYでchild入力・保存・termiosへ照合する。"""
import fcntl,itertools,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];profiles=[('japan','dos','日本\n'.encode(),b'\xbf\xbf'),('emoji','unix','A😀B'.encode(),b'A\xbfB'),('raw','mac',b'A\xffB\n',b'A\xffB'),('incomplete','dos',b'A\xe3\x81',b'\xe3\x81\xbf')];rows=[];output=Path('/tmp/rust-vim-shell-encoding-pty.json')
def run(profile,verb,binary,temporary,redo,native):
 name,ff,data,latin=profile;result={'profile':name,'verb':verb,'binary':binary,'temporary':temporary,'redo':redo,'native':native};raw=bytearray()
 with tempfile.TemporaryDirectory(prefix='rv-shell-encoding-pty-') as d:
  root=Path(d);launch=root/'launch';launch.write_bytes(b'launch\n');body=root/'body';body.write_bytes(data);seed=root/'seed';newline={'unix':b'\n','dos':b'\r\n','mac':b'\r'}[ff];initial_seed=b'base'+(newline if data.endswith(b'\n') else b'');seed.write_bytes(initial_seed);saved=root/'saved';got=root/'got';child=root/'child.py'
  child.write_text('import sys\nfrom pathlib import Path\nPath('+repr(str(got))+').write_bytes(sys.stdin.buffer.read())\n'+('sys.stdout.buffer.write(b"kept\\n")\n' if verb=='filter' else ''))
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
  def own():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
  args=([shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(ROOT/'target/debug/rust-vim'),'-u','NONE'])+[str(launch)]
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
   wait(lambda:b'launch' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw))
   setup=['set shell=/bin/sh '+('stmp' if temporary else 'nostmp')+(' nofixeol fileencodings=utf-8,cp932,euc-jp,latin1' if native else ''),'edit! ++enc=latin1 ++ff='+ff+' '+str(seed),'0read ++enc=utf-8 ++bad=keep ++ff=unix '+str(body),'$delete _','setlocal '+('bin' if binary else 'nobin')]
   for command in setup:os.write(master,(':'+command+'\r').encode());pump(.12)
   command=('write !' if verb=='write' else '%!')+'/usr/bin/python3 '+str(child);raw.clear();os.write(master,(':'+command+'\r').encode());wait(got.exists)
   if verb=='write':wait(lambda:b'Press ENTER or type command to continue' in raw);os.write(master,b'\r')
   pump(.2)
   if redo:os.write(master,b'u\x12');pump(.2)
   os.write(master,(':wq! ++enc=utf-8 '+str(saved)+'\r').encode());wait(lambda:proc.poll() is not None)
   ending=(b'\n' if binary else newline) if data.endswith(b'\n') else b'';expected=(b'kept' if verb=='filter' else data[:-1] if data.endswith(b'\n') else data)+ending
   expected_child=latin+((b'\n' if binary else newline) if data.endswith(b'\n') else b'') if temporary else data
   result.update(exit=proc.wait(),saved=list(saved.read_bytes()),expected=list(expected),child=list(got.read_bytes()),expected_child=list(expected_child),restored=termios.tcgetattr(slave)==before,source=list(body.read_bytes()),seed=list(seed.read_bytes()),launch=list(launch.read_bytes()))
   assert result['exit']==0 and result['restored'] and saved.read_bytes()==expected and got.read_bytes()==expected_child and body.read_bytes()==data and seed.read_bytes()==initial_seed and launch.read_bytes()==b'launch\n',result
   return result
  except Exception as error:result['error']=str(error);raise
  finally:
   result['raw']=list(raw);Path('/tmp/rust-vim-shell-encoding-pty-last.json').write_text(json.dumps(result,indent=2))
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for profile,verb,binary,temporary,redo in itertools.product(profiles,['write','filter'],[False,True],[False,True],[False,True]):
 row={'profile':profile[0],'verb':verb,'binary':binary,'temporary':temporary,'redo':redo};rows.append(row)
 try:
  row['native']=run(profile,verb,binary,temporary,redo,True);row['rust']=run(profile,verb,binary,temporary,redo,False)
  assert all(row['native'][k]==row['rust'][k] for k in ['saved','expected','child','expected_child','restored','source','seed','launch'])
 finally:output.write_text(json.dumps(rows,indent=2))
 print(profile[0],verb,binary,temporary,redo,'Main Latin1 bytes and termios matched',flush=True)
assert len(rows)==64
