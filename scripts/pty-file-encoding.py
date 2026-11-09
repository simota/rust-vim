#!/usr/bin/env python3
"""Mainの強制codec・コピー・論理空・shell tempfile/pipeを実byteで比較する。"""
import fcntl,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];rows=[];output=Path('/tmp/rust-vim-file-encoding-pty.json')
cases=[('edit','cp932',True),('edit','euc-jp',True),('edit','latin1',True),('bad-edit','utf-8',True),('copy','cp932',True),('empty-edit','cp932',True),('shell-bom','utf-8',True),*[(kind,'cp932',temporary) for kind in ['shell-read','shell-write'] for temporary in [True,False]]]
def run(kind,encoding,temporary,native):
 with tempfile.TemporaryDirectory(prefix='rust-vim-file-encoding-pty-') as d:
  root=Path(d);body=root/'body';other=root/'other';out=root/'out';got=root/'got';child=root/'child.py';initial='base\n本文\n'.encode();body.write_bytes(initial)
  valid={'cp932':b'\x93\xfa\x96\x7b\n','euc-jp':b'\xc6\xfc\xcb\xdc\n','latin1':b'\xffA\n'}
  data=b'A\xffB\n' if kind in ['bad-edit','copy'] else b'\x81' if kind=='empty-edit' else valid.get(encoding,b'A\n');other.write_bytes(data)
  payload=b'\xef\xbb\xbf' if kind=='shell-bom' else valid['cp932']
  child.write_text('import sys\nfrom pathlib import Path\n'+('Path('+repr(str(got))+').write_bytes(sys.stdin.buffer.read())\n' if kind=='shell-write' else '')+('sys.stdout.buffer.write('+repr(payload)+')\n' if kind!='shell-write' else ''))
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
     assert p(),(kind,native,proc.poll(),bytes(raw[-1200:]))
     return
    assert time.monotonic()<end,(kind,native,proc.poll(),bytes(raw[-1200:]));pump(.02)
  try:
   wait(lambda:b'base' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw));setup='set shell=/bin/sh '+('stmp' if temporary else 'nostmp')+(' nofixeol fileencodings=utf-8,cp932,euc-jp,latin1' if native else '');os.write(master,(':'+setup+'\r').encode());pump(.15)
   command=('write' if kind=='shell-write' else 'read')+' ++enc='+encoding+' !/usr/bin/python3 '+str(child) if kind.startswith('shell') else 'edit! ++enc='+encoding+' '+str(other)
   os.write(master,(':'+command+'\r').encode())
   if kind=='shell-write':wait(got.exists);wait(lambda:b'Press ENTER or type command to continue' in raw);os.write(master,b'\r')
   pump(.25)
   if kind=='copy':
    os.write(master,(':write '+str(out)+'\r').encode());wait(out.exists);pump(.1);os.write(master,b':q!\r')
   else:os.write(master,b':wq!\r' if kind in ['bad-edit','empty-edit'] else b':wq\r')
   wait(lambda:proc.poll() is not None)
   result={'exit':proc.wait(),'body':list(body.read_bytes()),'other':list(other.read_bytes()),'out':list(out.read_bytes()) if out.exists() else None,'child_input':list(got.read_bytes()) if got.exists() else None,'restored':termios.tcgetattr(slave)==before,'raw':list(raw)}
   assert result['exit']==0 and result['restored'],result
   if kind=='edit':assert bytes(result['other'])==data
   elif kind=='bad-edit':assert bytes(result['other'])==b'A?B\n'
   elif kind=='copy':assert bytes(result['out'])==b'A?B\n' and bytes(result['other'])==data
   elif kind=='empty-edit':assert result['other']==[]
   elif kind=='shell-bom':assert bytes(result['body'])==initial
   elif kind=='shell-read':assert bytes(result['body'])==b'base\n'+('日本\n'.encode() if temporary else payload)+'本文\n'.encode()
   elif kind=='shell-write':assert bytes(result['child_input'])==('base\n本文\n'.encode('cp932') if temporary else initial)
   return result
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for kind,encoding,temporary in cases:
 row={'kind':kind,'encoding':encoding,'temporary':temporary};rows.append(row)
 for who,native in [('native',True),('rust',False)]:row[who]=run(kind,encoding,temporary,native);output.write_text(json.dumps(rows,indent=2))
 assert all(row['native'][k]==row['rust'][k] for k in ['body','other','out','child_input']),row['kind']
 print(kind,encoding,temporary,'Main bytes/child input/termios matched',flush=True)
assert len(rows)==11
