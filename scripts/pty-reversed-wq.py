"""逆順wqの質問・終了拒否・保存内容・端末復元をNativeと比較する。"""
from pathlib import Path
import os,pty,fcntl,termios,struct,subprocess,select,time,json,errno,tempfile,shutil
ROOT=Path(__file__).resolve().parents[1];VIM=shutil.which('vim')
assert subprocess.check_output([VIM,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
output=Path(os.environ.get('RV_REVERSED_WQ_OBSERVATIONS',ROOT/'target/reversed-wq-pty.json'));output.parent.mkdir(parents=True,exist_ok=True)
fixture=tempfile.TemporaryDirectory(prefix='rv-reversed-wq-')
B=Path(os.environ.get('RV_REVERSED_WQ_FIXTURE',fixture.name));B.mkdir(parents=True,exist_ok=True)
SOURCE=B/'source';DEST=B/'written';SCREEN=ROOT/'target/debug/examples/command-screen'
original=b'alpha\n beta\nlast\n';rows=[]
def observe(command,answer,native,modified):
 SOURCE.write_bytes(original);DEST.unlink(missing_ok=True)
 master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave);raw=bytearray()
 def own():
  os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
 args=([VIM,'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(ROOT/'target/debug/rust-vim')])+[str(SOURCE)]
 process=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,preexec_fn=own,env={**os.environ,'TERM':'xterm-256color'})
 def pump(duration):
  end=time.monotonic()+duration
  while time.monotonic()<end:
   if select.select([master],[],[],min(.01,max(0,end-time.monotonic())))[0]:
    try:data=os.read(master,65536)
    except OSError as e:
     if e.errno==errno.EIO:return
     raise
    if not data:return
    raw.extend(data)
 def screen():
  d=json.loads(subprocess.check_output([str(SCREEN),'--full'],input=bytes(raw),timeout=10));return {'cursor':d['cursor'],'rows':[''.join(row).rstrip() for row in d['grid']]}
 def wait(pred):
  end=time.monotonic()+10
  while not pred():
   if process.poll() is not None:
    assert pred(),bytes(raw[-1800:])
    return
   assert time.monotonic()<end,bytes(raw[-1800:]);pump(.02)
 try:
  wait(lambda:any('alpha' in line for line in screen()['rows']) and not termios.tcgetattr(slave)[3]&termios.ISIG)
  if modified:os.write(master,b'iX\x1b');pump(1.1)
  os.write(master,(':'+command+'\r').encode());wait(lambda:any('Backwards range given' in line for line in screen()['rows']));pump(.1);question=screen()
  os.write(master,answer);pump(.35)
  if answer in [b'y',b'Yy']:
   if not modified or 'wq!' in command:
    wait(lambda:process.poll() is not None)
   else:
    wait(lambda:any('E162:' in line for line in screen()['rows']) and any('Press ENTER' in line for line in screen()['rows'][-3:]))
  response=None;ack=False
  if process.poll() is None:
   response=screen()
   if any('Press ENTER' in line for line in response['rows'][-3:]):
    ack=True;os.write(master,b'\r');pump(.35)
  exited=process.poll() is not None
  following=None
  if not exited:
   following=screen();os.write(master,b':q!\r');wait(lambda:process.poll() is not None)
  pump(.05)
  return {'question':question,'response':response,'ack':ack,'following':following,'exited':exited,'exit':process.wait(),'restored':termios.tcgetattr(slave)==before,'source':list(SOURCE.read_bytes()),'destination':list(DEST.read_bytes()) if DEST.exists() else None,'raw':list(raw)}
 except BaseException:
  output.with_suffix('.failure.json').write_text(json.dumps({
   'command':command,'answer':list(answer),'native':native,'raw':list(raw),
   'source':list(SOURCE.read_bytes()),'destination':list(DEST.read_bytes()) if DEST.exists() else None,
   'exit':process.poll(),'restored':termios.tcgetattr(slave)==before,
  }))
  raise
 finally:
  if process.poll() is None:process.kill();process.wait()
  os.close(master);os.close(slave)
cases=[(f'3,1wq {DEST}',False),(f'2,1wq! {DEST}',True),(f'3,1wq {DEST} | bogus',True)]
try:
 for command,modified in cases:
  for answer in [b'y',b'n',b'Yy',b'\x1b',b'\x03']:
   row={'command':command,'modified':modified,'answer':list(answer)}
   for name,native in [('native',True),('rust',False)]:
    row[name]=observe(command,answer,native,modified)
    output.with_suffix('.partial.json').write_text(json.dumps(row))
   fields=['question','response','ack','following','exited','exit','restored','source','destination']
   row['differences']=[key for key in fields if row['native'][key]!=row['rust'][key]]
   accepted=answer in [b'y',b'Yy']
   text=(b'X' if modified else b'')+original
   expected=list(b''.join(text.splitlines(keepends=True)[:2]) if command.startswith('2,1') else text) if accepted else None
   for name in ['native','rust']:
    actual=row[name]
    if actual['source']!=list(original) or actual['destination']!=expected:row['differences'].append(name+' independent files')
    if actual['exited']!=(accepted and not (modified and 'wq!' not in command)) or actual['exit']!=0 or not actual['restored']:row['differences'].append(name+' independent exit/TTY')
   rows.append(row)
   output.write_text(json.dumps(rows));print(len(rows),row['differences'],flush=True)
 assert len(rows)==15 and not any(r['differences'] for r in rows)
finally:
 output.write_text(json.dumps(rows))
 fixture.cleanup()

print('Reversed wq: 15 pending/response/following screens, independent files, exits and TTY matched Vim 8.2',flush=True)
