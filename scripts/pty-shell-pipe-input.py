#!/usr/bin/env python3
"""pipeの物理行入力・write時の破棄・filter後のtypeahead・SIGINTをNativeへ比較する。"""
import fcntl,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];NATIVE=shutil.which('vim');assert subprocess.check_output([NATIVE,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
rows=[];output=Path('/tmp/rust-vim-shell-pipe-input-pty.json')
def run(kind,native):
 with tempfile.TemporaryDirectory(prefix='rust-vim-shell-pipe-input-') as d:
  root=Path(d);body=root/'body';body.write_bytes(b'aaa\nbbb\n');ready=root/'ready';got=root/'got';child=root/'child.py';done=root/'done'
  literal_eof=kind in ['literal-eof','literal-eof-error']
  code='import signal,sys,time\nfrom pathlib import Path\nsignal.signal(signal.SIGINT,signal.SIG_DFL)\n'
  if kind=='interrupt':code+='sys.stdout.buffer.write(b"PART\\n");sys.stdout.buffer.flush()\n'
  code+='Path('+repr(str(ready))+').write_text("ready")\n'
  if kind=='interrupt':code+='time.sleep(30)\n'
  else:
   code+='data=sys.stdin.buffer.'+('readline()' if kind in ['readline','canonical-eof'] else 'read(1)' if kind=='read-one-typeahead' else 'read()')+'\nPath('+repr(str(got))+').write_bytes(data)\n'
   if kind=='read-one-typeahead':code+='time.sleep(.003)\n'
   elif kind!='readline':code+='time.sleep(.3)\n'
   code+='sys.stdout.buffer.write('+('b"eof\\n"' if literal_eof else 'data')+');sys.stdout.buffer.flush()\nPath('+repr(str(done))+').write_text("done")\n'
   if kind=='literal-eof-error':code+='raise SystemExit(7)\n'
  child.write_text(code)
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
  def own():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
  args=([NATIVE,'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(ROOT/'target/debug/rust-vim'),'-u','NONE'])+[str(body)]
  proc=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,preexec_fn=own,env={**os.environ,'TERM':'xterm-256color','SHELL':'/bin/sh'});raw=bytearray()
  def pump(t):
   end=time.monotonic()+t
   while time.monotonic()<end:
    if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:raw.extend(os.read(master,65536))
  def wait(p):
   end=time.monotonic()+10
   while not p():
    if proc.poll() is not None:
     assert p(),(kind,native,proc.poll(),bytes(raw[-2000:]))
     return
    assert time.monotonic()<end,(kind,native,proc.poll(),bytes(raw[-2000:]));pump(.02)
  try:
   wait(lambda:b'aaa' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw));os.write(master,b':set nostmp\r');pump(.15)
   command='w !' if kind=='write-discard' else '%!' if kind=='filter-typeahead' else 'r !'
   os.write(master,(':'+command+'/usr/bin/python3 '+str(child)+'\r').encode());wait(ready.exists);attrs=termios.tcgetattr(slave);cooked={k:bool(attrs[3]&getattr(termios,k)) for k in ['ICANON','ECHO','ISIG']};assert all(cooked.values()),cooked
   if literal_eof:
    attrs[3] &= ~(termios.ICANON | termios.ECHO)
    attrs[6][termios.VMIN] = 1
    attrs[6][termios.VTIME] = 0
    termios.tcsetattr(slave, termios.TCSANOW, attrs)
    os.write(master,b'\x04')
    wait(done.exists)
   elif kind=='canonical-eof':
    os.write(master,b'\x04')
    pump(.15)
    assert not got.exists(), ('canonical EOF closed the child pipe', native)
    os.write(master,b'payload\n')
    wait(done.exists)
   elif kind=='interrupt':os.write(master,b'\x03')
   elif kind in ['readline','read-one-typeahead']:pump(.1);os.write(master,b'payload\n' if kind=='readline' else b'.x\n');wait(got.exists)
   else:os.write(master,b'x\n');wait(done.exists)
   if kind in ['interrupt','write-discard','literal-eof-error']:
    wait(lambda:b'Press ENTER or type command to continue' in raw);os.write(master,b'\r')
   pump(.3);os.write(master,b':wq\r');wait(lambda:proc.poll() is not None)
   result={'ack_prompt':b'Press ENTER or type command to continue' in raw,'exit':proc.wait(),'saved':list(body.read_bytes()),'input':list(got.read_bytes()) if got.exists() else None,'cooked':cooked,'termios_restored':termios.tcgetattr(slave)==before,'raw':list(raw)}
   expected={
    'readline':b'aaa\npayload\nbbb\n',
    'canonical-eof':b'aaa\npayload\nbbb\n',
    'literal-eof':b'aaa\neof\nbbb\n',
    'literal-eof-error':b'aaa\neof\nbbb\n',
    'interrupt':b'aaa\nPART\nbbb\n',
    'filter-typeahead':b'aa\nbbb\n',
    'read-one-typeahead':b'aaa\n.\nbbb\n',
   }.get(kind,b'aaa\nbbb\n')
   if literal_eof:
    assert b'^D' in raw and b'\x04' not in raw, ('literal EOF echo', native)
    assert result['input']==[],result
   if kind=='literal-eof-error':assert b'shell returned 7' in raw,result
   assert result['ack_prompt']==(kind not in ['filter-typeahead','literal-eof']),result
   assert result['exit']==0 and result['termios_restored'] and bytes(result['saved'])==expected,result
   return result
  except Exception as error:return {'error':str(error),'raw':list(raw),'saved':list(body.read_bytes())}
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
for kind in ['readline','write-discard','filter-typeahead','interrupt','read-one-typeahead',
             'canonical-eof','literal-eof','literal-eof-error']:
 row={'kind':kind};rows.append(row)
 for who,native in [('native',True),('rust',False)]:
  row[who]=run(kind,native);output.write_text(json.dumps(rows));assert 'error' not in row[who],row
 assert row['native']['input']==row['rust']['input'],row
 print('Shell pipe physical input',kind,'matched',flush=True)
