#!/usr/bin/env python3
"""複数起動確認のEOF/resize/SIGINTを同じ入力で比較する。"""
from pathlib import Path
import fcntl,hashlib,json,os,pty,select,signal,shutil,struct,subprocess,tempfile,time,termios
ROOT=Path(__file__).resolve().parents[1]
OUT=Path(os.environ.get('RV_STARTUP_MULTI_OBSERVATIONS',ROOT/'target/startup-multiple-confirm-pty.json'));OUT.parent.mkdir(parents=True,exist_ok=True)
VIM=shutil.which('vim');BINARY=str(Path(os.environ.get('RV_BIN',ROOT/'target/debug/rust-vim')).resolve());SCREEN=str(ROOT/'target/debug/examples/command-wrap-screen')
VERSION=subprocess.check_output([VIM,'--version'],text=True);assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
CLOCK=OUT.with_name(OUT.stem+'-clock.so')
subprocess.run(['cc','-Wall','-Wextra','-Werror','-shared','-fPIC',str(ROOT/'scripts/support/startup-wall-clock.c'),'-ldl','-o',str(CLOCK)],check=True)
subprocess.run(['python3','-c','import time; assert time.time()==1000; before=time.monotonic(); time.sleep(.02); assert time.monotonic()-before>=.02'],env={**os.environ,'LD_PRELOAD':str(CLOCK)},check=True)
TEXT=b'abc\nnext\nlast\nend\n'
plans=[('first-shrink',[(12,40)],[],False),('first-grow',[(30,100)],[],False),('second-shrink',[],[(12,40)],False),('second-grow',[],[(30,100)],False),('second-interrupt',[],[],True),('second-shrink-interrupt',[],[(12,40)],True)]
results=[]
cases=[(prefix,label,first,second,interrupt,b'\r') for prefix in ['empty','io'] for label,first,second,interrupt in plans]
cases += [(prefix,'second-interrupt-'+label,[],[],True,ack) for prefix in ['empty','io'] for label,ack in [('x',b'x'),('command',b':normal! iQ\r')]]
cases += [('generated',label,first,second,interrupt,b'\r') for label,first,second,interrupt in plans]
cases += [('generated','second-interrupt-'+label,[],[],True,ack)
          for label,ack in [('x',b'x'),('command',b':normal! iQ\r')]]
for prefix,label,first_plan,second_plan,interrupt,ack in cases:
  label=prefix+'-'+label
  prelude={'empty':b'','io':b'edit! @SOURCE@\n','generated':b'normal! i'+b'Z'*1025+b'\np\n'}[prefix]
  config=prelude+b's/^/Z/c\ns/^/Q/c\nnormal! iT\n'
  first={'empty':b'Z','io':b'Zabc','generated':b'Z'*1026}[prefix]
  tail=b'\n' if prefix=='generated' else b'\nnext\nlast\nend\n'
  expected=(first if interrupt else b'TQ'+first)+tail
  if label.endswith('-x'):expected=first[1:]+tail
  if label.endswith('-command'):expected=b'Q'+first+tail
  row={'ack':list(ack),'label':label,'config':list(config),'first_plan':first_plan,'second_plan':second_plan,'interrupt':interrupt,'expected':list(expected)}
  for who,binary,native in [('native',VIM,True),('rust',BINARY,False)]:
   with tempfile.TemporaryDirectory(prefix='rv-multi-') as directory:
    root=Path(directory);source=root/'source';source.write_bytes(TEXT);rc=root/'init.vim';rc.write_bytes(config.replace(b'@SOURCE@',str(source).encode()));saved=root/'saved'
    master,slave=pty.openpty();sizes=[[0,24,80]];fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
    args=[binary,'-Nu',str(rc),'-N','-n','-i','NONE'] if native else [binary,'-u',str(rc)]
    process=subprocess.Popen(args+([str(source)] if prefix!='generated' else []),stdin=slave,stdout=slave,stderr=slave,env={**os.environ,'HOME':directory,'TERM':'xterm-256color','LD_PRELOAD':str(CLOCK)})
    raw=bytearray();events=[];frames=[]
    def pump(seconds):
     end=time.monotonic()+seconds
     while time.monotonic()<end:
      if select.select([master],[],[],min(.01,max(0,end-time.monotonic())))[0]:raw.extend(os.read(master,65536))
    def screen():
     value=json.loads(subprocess.check_output([SCREEN],input=json.dumps([list(raw),sizes]).encode(),timeout=10))
     return {'cursor':value['cursor'],'rows':[''.join(x).rstrip().replace(directory,'<root>') for x in value['grid']]}
    def capture(phase):
     flags=termios.tcgetattr(slave)[3];frames.append({'phase':phase,'screen':screen(),'canonical':bool(flags&termios.ICANON),'echo':bool(flags&termios.ECHO),'exit':process.poll()})
    def send(data):events.append({'input':list(data),'raw_size':len(raw)});os.write(master,data)
    def resize(plan,phase):
     for rows,cols in plan:
      sizes.append([len(raw),rows,cols]);fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',rows,cols,0,0));os.kill(process.pid,signal.SIGWINCH);events.append({'resize':[rows,cols],'raw_size':len(raw)});pump(.3);capture(phase)
    try:
     deadline=time.monotonic()+10
     while not any('^E/^Y)?' in x for x in screen()['rows']):
      assert time.monotonic()<deadline,(label,who,screen());pump(.02)
     pump(.15);capture('first-question');resize(first_plan,'first-resize');send(b'y\x04');pump(.3);capture('second-question');resize(second_plan,'second-resize')
     if interrupt:
      process.send_signal(signal.SIGINT);events.append({'signal':'SIGINT','raw_size':len(raw)});pump(.2);capture('second-signal');send(b'\r')
     else:send(b'y\x04')
     pump(.3);capture('after-second-response')
     acknowledgements=[];deadline=time.monotonic()+10
     while any('Press ENTER' in x for x in screen()['rows']):
      assert time.monotonic()<deadline,(label,who,screen());send(ack if not acknowledgements else b'\r');pump(.15);acknowledgements.append(screen())
     capture('ready');send((':wq! ++enc=utf-8 '+str(saved)+'\r').encode());deadline=time.monotonic()+10
     while process.poll() is None:
      assert time.monotonic()<deadline,(label,who,screen());pump(.02)
     row[who]={'frames':frames,'acknowledgements':acknowledgements,'saved':list(saved.read_bytes()) if saved.is_file() else None,'source':list(source.read_bytes()),'exit':process.wait(),'restored':termios.tcgetattr(slave)==before,'raw':list(raw),'sizes':sizes,'events':events,'binary_sha256':hashlib.sha256(Path(binary).read_bytes()).hexdigest()}
     OUT.with_name(OUT.stem+'-partial.json').write_text(json.dumps({'previous':results,'current':row}));assert row[who]['source']==list(TEXT)
     if native:assert row[who]['exit']==0 and row[who]['restored'] and bytes(row[who]['saved'])==expected,(label,row[who]['saved'],list(expected))
    except BaseException:
     OUT.with_name(OUT.stem+'-unexpected.json').write_text(json.dumps({'previous':results,'current':row,'who':who,'raw':list(raw),'frames':frames,'events':events,'screen':screen()}));raise
    finally:
     if process.poll() is None:process.kill();process.wait()
     os.close(master);os.close(slave)
  row['differences']=[k for k in ['frames','acknowledgements','saved','source','exit','restored'] if row['native'][k]!=row['rust'][k]];results.append(row);OUT.write_text(json.dumps({'version':VERSION,'clock_sha256':hashlib.sha256(CLOCK.read_bytes()).hexdigest(),'observations':results}));print(label,row['differences'],flush=True)
assert len(results)==24
assert not any(r['differences'] for r in results)
print(f'Startup confirmations: {len(results)} multiple-question Native/Main comparisons passed',flush=True)
