#!/usr/bin/env python3
"""起動editのopen・readの中断、診断、遅着無視をNative/Mainで比較する。"""
from pathlib import Path
import os,json,shutil,pty,fcntl,struct,termios,subprocess,select,tempfile,time,signal,hashlib
repo=Path(__file__).resolve().parents[1];out=Path(os.environ.get('RV_STARTUP_IO_INTERRUPT_OBSERVATIONS', repo/'target/startup-io-interrupt-pty.json'));out.parent.mkdir(parents=True,exist_ok=True);rows=[]
vim=shutil.which('vim');version=subprocess.check_output([vim,'--version'],text=True);assert version.startswith('VIM - Vi IMproved 8.2 ')
gate=out.with_name(out.stem+'-read-gate.so')
subprocess.run(['cc','-Wall','-Wextra','-Werror','-shared','-fPIC',str(repo/'scripts/support/pause-startup-read.c'),'-ldl','-o',str(gate)],check=True)
binaries=[('native',vim),('rust',str(Path(os.environ.get('RV_BIN',repo/'target/debug/rust-vim')).resolve()))]
for regular,who,binary in [(regular,who,binary) for regular in (False,True) for who,binary in binaries]:
 with tempfile.TemporaryDirectory(prefix='rv-io-interrupt-') as directory:
  root=Path(directory);source=root/'source';source.write_bytes(b'abc\nnext\n');target=root/'waiting';rc=root/'init.vim';config=('edit! '+str(target)+'\nnormal! iBAD\n').encode();rc.write_bytes(config);saved=root/'saved'
  env={**os.environ,'HOME':directory,'TERM':'xterm-256color'}
  if regular:
   target.write_bytes(b'worker tail\n');(root/'armed').touch()
   env.update(LD_PRELOAD=str(gate),RV_PAUSE_READ_PATH=str(target),RV_PAUSE_READ_ARMED=str(root/'armed'),
              RV_PAUSE_READ_WAITING=str(root/'reading'),RV_PAUSE_READ_RELEASE=str(root/'release'))
  else:
   os.mkfifo(target)
  m,s=pty.openpty();fcntl.ioctl(s,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(s);raw=bytearray();events=[]
  args=([binary,'-Nu',str(rc),'-N','-n','-i','NONE'] if who=='native' else [binary,'-u',str(rc)])+[str(source)]
  p=subprocess.Popen(args,stdin=s,stdout=s,stderr=s,env=env)
  def pump(seconds):
   end=time.monotonic()+seconds
   while time.monotonic()<end:
    if select.select([m],[],[],min(.01,max(0,end-time.monotonic())))[0]:raw.extend(os.read(m,65536))
  def screen():
   v=json.loads(subprocess.check_output([str(repo/'target/debug/examples/command-wrap-screen')],input=json.dumps([list(raw),[[0,24,80]]]).encode(),timeout=10));return {'cursor':v['cursor'],'rows':[''.join(x).rstrip().replace(directory,'<root>') for x in v['grid']]}
  def waiting():
   result={}
   for path in Path('/proc/'+str(p.pid)+'/task').glob('*/wchan'):
    try:result[path.parent.name]=path.read_text().strip()
    except FileNotFoundError:pass
   return result
  try:
   deadline=time.monotonic()+10
   while True:
    channels=waiting()
    if regular and (root/'reading').exists() and b'"~/waiting" ' in raw:break
    if not regular and 'wait_for_partner' in channels.values():break
    assert time.monotonic()<deadline,(who,channels,screen());pump(.01)
   events.append({'phase':'read-blocked' if regular else 'fifo-open-blocked','wchan':channels,'raw_size':len(raw)});os.kill(p.pid,signal.SIGINT)
   if regular:(root/'release').touch()
   pump(.3)
   interrupted={'screen':screen(),'wchan':waiting(),'exit':p.poll()};events.append({'phase':'after-sigint-before-producer','raw_size':len(raw)})
   if not regular:
    writer=os.open(target,os.O_RDWR|os.O_NONBLOCK)
    try:os.write(writer,b'worker tail\n')
    finally:os.close(writer)
   pump(.3);acks=[];deadline=time.monotonic()+10
   while any('Press ENTER' in x for x in screen()['rows']):
    assert time.monotonic()<deadline,(who,screen());os.write(m,b'\r');pump(.15);acks.append(screen())
   ready=screen();os.write(m,(':wq! ++enc=utf-8 '+str(saved)+'\r').encode());deadline=time.monotonic()+10
   while p.poll() is None:
    assert time.monotonic()<deadline,(who,screen());pump(.02)
   row={'regular':regular,'who':who,'config':list(config),'args':args,'binary_sha256':hashlib.sha256(Path(binary).read_bytes()).hexdigest(),'events':events,'interrupted':interrupted,'ready':ready,'acks':acks,'saved':list(saved.read_bytes()),'source':list(source.read_bytes()),'exit':p.wait(),'restored':before==termios.tcgetattr(s),'raw':list(raw)};rows.append(row);out.write_text(json.dumps(rows,indent=2));assert row['exit']==0 and row['restored'];assert bytes(row['source'])==b'abc\nnext\n';print(who,bytes(row['saved']),interrupted['wchan'],flush=True)
  except BaseException:
   out.with_name(out.stem+'-unexpected.json').write_text(json.dumps({'rows':rows,'who':who,'events':events,'screen':screen(),'wchan':waiting(),'raw':list(raw),'exit':p.poll()}));raise
  finally:
   if p.poll() is None:p.kill();p.wait()
   os.close(m);os.close(s)
assert len(rows)==4
for a,b in ((rows[0],rows[1]),(rows[2],rows[3])):
 differences=[key for key in ['ready','acks','saved','source','exit','restored'] if a[key]!=b[key]]
 if a['interrupted']['screen']!=b['interrupted']['screen']:differences.append('interrupt_screen')
 print('read' if a['regular'] else 'open','differences',differences,flush=True)
 assert not differences
