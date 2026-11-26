#!/usr/bin/env python3
"""複数起動確認のEOF/resize/SIGINTを同じ入力で比較する。"""
from pathlib import Path
import fcntl,hashlib,json,os,pty,re,select,signal,shutil,struct,subprocess,tempfile,time,termios
ROOT=Path(__file__).resolve().parents[1]
OUT=Path(os.environ.get('RV_STARTUP_MULTI_OBSERVATIONS',ROOT/'target/startup-multiple-confirm-pty.json'));OUT.parent.mkdir(parents=True,exist_ok=True)
VIM=shutil.which('vim');BINARY=str(Path(os.environ.get('RV_BIN',ROOT/'target/debug/rust-vim')).resolve());SCREEN=str(ROOT/'target/debug/examples/command-wrap-screen')
VERSION=subprocess.check_output([VIM,'--version'],text=True);assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
CLOCK=OUT.with_name(OUT.stem+'-clock.so')
subprocess.run(['cc','-Wall','-Wextra','-Werror','-shared','-fPIC',str(ROOT/'scripts/support/startup-wall-clock.c'),'-ldl','-o',str(CLOCK)],check=True)
READ_GATE=OUT.with_name(OUT.stem+'-read-gate.so')
subprocess.run(['cc','-Wall','-Wextra','-Werror','-shared','-fPIC',str(ROOT/'scripts/support/pause-startup-read.c'),'-ldl','-o',str(READ_GATE)],check=True)
subprocess.run(['python3','-c','import time; assert time.time()==1000; before=time.monotonic(); time.sleep(.02); assert time.monotonic()-before>=.02'],env={**os.environ,'LD_PRELOAD':str(CLOCK)},check=True)
TEXT=b'abc\nnext\nlast\nend\n'
plans=[('first-shrink',[(12,40)],[],False),('first-grow',[(30,100)],[],False),('second-shrink',[],[(12,40)],False),('second-grow',[],[(30,100)],False),('second-interrupt',[],[],True),('second-shrink-interrupt',[],[(12,40)],True)]
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('startup-multiple-confirm-native.json').read_text(encoding='utf-8'))
results=[]
cases=[(prefix,label,first,second,interrupt,b'\r') for prefix in ['empty','io'] for label,first,second,interrupt in plans]
cases += [(prefix,'second-interrupt-'+label,[],[],True,ack) for prefix in ['empty','io'] for label,ack in [('x',b'x'),('command',b':normal! iQ\r')]]
cases += [('generated',label,first,second,interrupt,b'\r') for label,first,second,interrupt in plans]
cases.append(('generated','first-narrower-taller',[(25,44)],[],False,b'\r'))
cases.append(('generated-spaces','first-narrower-taller',[(30,50)],[],False,b'\r'))
cases += [('generated','second-interrupt-'+label,[],[],True,ack)
          for label,ack in [('x',b'x'),('command',b':normal! iQ\r')]]
intervening_lengths={'print-short':3,'print-boundary':1022,'print-overflow':1025,'print-multiple-blocks':2049}
cases += [(prefix,label,[],[],interrupt,ack) for prefix in intervening_lengths
          for label,interrupt,ack in [('accept',False,b'\r'),('interrupt-x',True,b'x')]]
cases.append(('print-overflow','interrupt-command',[],[],True,b':normal! iQ\r'))
viewport_cases={str(target): (1, target, False, False) for target in (23,24,35,36,75)}
viewport_cases.update({'35-silent':(1,35,True,False), 'reverse-near':(70,52,False,False),
                       'wrapped-far':(1,45,False,True), 'wrapped-reverse':(48,27,False,True),
                       'same-command':(1,49,False,False), 'small-print':(1,35,False,False),
                       'large-print':(1,48,False,False), 'shrink-20':(1,20,False,False),
                       'shrink-35':(1,35,False,True), 'grow-35':(1,35,False,False),
                       'grow-48':(1,48,True,False)})
viewport_resizes={'shrink-20':[(12,40)], 'shrink-35':[(12,40)],
                  'grow-35':[(30,100)], 'grow-48':[(30,100)]}
second_file_cases={'second-file-near':(1,24,False,False), 'second-file-far':(1,48,False,False),
                   'silent-second-file-near':(1,35,True,False), 'silent-second-file-wrapped':(1,45,True,True),
                   'second-file-short':(1,4,False,False), 'silent-second-file-short':(1,4,True,False)}
reload_cases={'reload-near':(1,24,False,False), 'silent-reload-far':(1,48,True,False)}
viewport_cases.update(second_file_cases)
viewport_cases.update(reload_cases)
cases += [('viewport',label,viewport_resizes.get(label,[]),[],False,b'\r') for label in viewport_cases]
cases.append(('empty','readonly-second',[],[],False,b'\r'))
cases.append(('empty','readonly-second-wait',[],[],False,b'\r'))
for prefix,label,first_plan,second_plan,interrupt,ack in cases:
  viewport=viewport_cases.get(label) if prefix=='viewport' else None
  opens_second_file=prefix=='viewport' and label in second_file_cases
  reloads_file=prefix=='viewport' and label in reload_cases
  label=prefix+'-'+label
  readonly=label.startswith('empty-readonly-second')
  intervening=prefix in intervening_lengths
  generated=prefix in ('generated','generated-spaces') or intervening
  length=intervening_lengths.get(prefix,1025)
  if generated:
   body=b'ab cd  ef '*120 if prefix=='generated-spaces' else b'Z'*length
   prelude=b'normal! i'+body+b'\np\n'
   first=b'Z'+body
   tail=b'\n'
  else:
   prelude=b'edit! @SOURCE@\n' if prefix=='io' else b''
   first=b'Zabc' if prefix=='io' else b'Z'
   tail=b'\nnext\nlast\nend\n'
  config=prelude+b's/^/Z/c\n'+(b'p\n' if intervening else b'')+b's/^/Q/c\nnormal! iT\n'
  expected=(first if interrupt else b'TQ'+first)+tail
  if label.endswith('-x'):expected=first[1:]+tail
  if label.endswith('-command'):expected=b'Q'+first+tail
  original=TEXT
  second_original=None
  if viewport:
   first_line,target,silent,wrapped=viewport
   same_command=label=='viewport-same-command'
   original_lines=[]
   for line in range(1,7 if opens_second_file and label.endswith('-short') else 76):
    content=b'w'*1420 if label=='viewport-large-print' and line==70 else b'x'*80 if wrapped and line%3==0 else b''
    match=b'AA' if same_command and line not in (first_line,target) else b'ZZ'
    original_lines.append(f'line {line:02} '.encode()+content+match+b'\n')
   original=b''.join(original_lines)
   config=(b'silent ' if silent else b'')+b'edit! @SOURCE@\n'
   if opens_second_file or reloads_file:
    modifier=b'silent ' if silent else b''
    target_file=b'@SOURCE@'
    if opens_second_file:
     original_lines=[line.replace(b'line ',b'file ',1) for line in original_lines]
     second_original=b''.join(original_lines)
     original=b''.join(f'line {line:02} ZZ\n'.encode() for line in range(1,76))
     target_file=b'@SECOND@'
    config=(b'edit! @SOURCE@\n1s/ZZ/XX/c\n'+modifier+b'edit! '+target_file+b'\n'
            +f'{target}s/ZZ/YY/c\n'.encode())
   elif same_command:
    config+=b'%s/ZZ/YY/gc\n'
   else:
    printed={'viewport-small-print':b'1p\n', 'viewport-large-print':b'70p\n'}.get(label,b'')
    config+=f'{first_line}s/ZZ/XX/c\n'.encode()+printed+f'{target}s/ZZ/YY/c\n'.encode()
   if not (opens_second_file or reloads_file):
    original_lines[first_line-1]=original_lines[first_line-1].replace(b'ZZ',b'YY' if same_command else b'XX')
   original_lines[target-1]=original_lines[target-1].replace(b'ZZ',b'YY')
   expected=b''.join(original_lines)
  row={'ack':list(ack),'label':label,'config':list(config),'first_plan':first_plan,'second_plan':second_plan,'interrupt':interrupt,'expected':list(expected)}
  for who,binary,native in [('native',VIM,True),('rust',BINARY,False)]:
   with tempfile.TemporaryDirectory(prefix='rv-multi-') as directory:
    root=Path(directory);source=root/'source';source.write_bytes(original);rc=root/'init.vim';saved=root/'saved'
    if readonly:source.chmod(0o444)
    second=root/'second'
    if second_original is not None:second.write_bytes(second_original)
    rc.write_bytes(config.replace(b'@SOURCE@',os.fsencode(source)).replace(b'@SECOND@',os.fsencode(second)))
    master,slave=pty.openpty();sizes=[[0,24,80]];fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
    args=[binary,'-Nu',str(rc),'-N','-n','-i','NONE'] if native else [binary,'-u',str(rc)]
    env={**os.environ,'HOME':directory,'TERM':'xterm-256color','LD_PRELOAD':str(CLOCK)}
    if opens_second_file or reloads_file:
     gate={'PATH':second if opens_second_file else source,'ARMED':root/'armed',
           'WAITING':root/'waiting','RELEASE':root/'release'}
     env.update({f'RV_PAUSE_READ_{name}':str(path) for name,path in gate.items()})
     env['LD_PRELOAD']+=f':{READ_GATE}'
    process=subprocess.Popen(args+([str(source)] if not generated else []),stdin=slave,stdout=slave,stderr=slave,env=env)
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
     pump(.15);capture('first-question');resize(first_plan,'first-resize');offset=len(raw)
     if opens_second_file or reloads_file:gate['ARMED'].touch()
     send(b'y\x04')
     if readonly:
      deadline=time.monotonic()+5
      while b'W10: Warning: Changing a readonly file' not in raw[offset:]:
       assert process.poll() is None and time.monotonic()<deadline,(label,who,screen())
       pump(.02)
      capture('readonly-warning')
     if opens_second_file or reloads_file:
      deadline=time.monotonic()+10
      while not gate['WAITING'].exists():
       assert process.poll() is None and time.monotonic()<deadline,(label,who,screen())
       pump(.02)
      prefix=b'"~/second" ' if opens_second_file else b'"~/source" '
      while not silent and prefix not in raw[offset:] and time.monotonic()<deadline:
       pump(.02)
      pump(.04)
      reading=bytes(raw[offset:]);events.append({'phase':'blocked-read','raw_size':len(raw),'prefix':list(reading)})
      assert (prefix not in reading)==silent and b'replace with YY' not in reading,(label,who,reading)
      gate['RELEASE'].touch()
     if viewport:
      deadline=time.monotonic()+10
      question_row=first_plan[-1][0] if first_plan else 24
      ready_sequence=f'\x1b[{question_row};35H\x1b[?25h'.encode()
      while ready_sequence not in raw[offset:]:
       assert process.poll() is None and time.monotonic()<deadline,(label,who,screen())
       pump(.02)
     pump(.3)
     if label=='empty-readonly-second-wait':
      deadline=time.monotonic()+5
      while screen()['cursor']!=[33,23]:
       assert process.poll() is None and time.monotonic()<deadline,(label,who,screen())
       pump(.02)
     capture('second-question');resize(second_plan,'second-resize')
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
     if intervening:
      pump(.05)
      first_output=(length-1)//1024*1024
      pending=2*length+1-first_output
      between_output=(pending-1)//1024*1024
      between=bytes(raw[events[0]['raw_size']:events[1]['raw_size']])
      printed,question,_=between.partition(b'replace with Q (y/n/a/q/l/^E/^Y)?')
      assert question and len(printed)-len(printed.rstrip(b'Z'))==between_output,(label,who,printed)
      _,restored_screen,stdout=bytes(raw).rpartition(b'\x1b[?1049l')
      stdout=re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',stdout).lstrip(b'\r\n')
      assert restored_screen and stdout==b'Z'*(pending-between_output),(label,who,stdout)
     if opens_second_file or reloads_file:
      first_reply,second_reply,*_=[event['raw_size'] for event in events if 'input' in event]
      between=bytes(raw[first_reply:second_reply])
      before_question,prompt,_=between.partition(b'replace with YY (y/n/a/q/l/^E/^Y)?')
      assert prompt,(label,who,between)
      filename=b'"~/second"' if opens_second_file else b'"~/source"'
      report=re.search(re.escape(filename)+rb' \d+L, \d+B',before_question)
      if silent:
       assert filename not in before_question,(label,who,before_question)
      else:
       assert report and b'\n' not in before_question[report.end():],(label,who,before_question)
     row[who]={'frames':frames,'acknowledgements':acknowledgements,'saved':list(saved.read_bytes()) if saved.is_file() else None,'source':list(source.read_bytes()),'exit':process.wait(),'restored':termios.tcgetattr(slave)==before,'raw':list(raw),'sizes':sizes,'events':events,'binary_sha256':hashlib.sha256(Path(binary).read_bytes()).hexdigest()}
     OUT.with_name(OUT.stem+'-partial.json').write_text(json.dumps({'previous':results,'current':row}));assert row[who]['source']==list(original)
     if second_original is not None:assert second.read_bytes()==second_original
     if native:assert row[who]['exit']==0 and row[who]['restored'] and bytes(row[who]['saved'])==expected,(label,row[who]['saved'],list(expected))
    except BaseException:
     OUT.with_name(OUT.stem+'-unexpected.json').write_text(json.dumps({'previous':results,'current':row,'who':who,'raw':list(raw),'frames':frames,'events':events,'screen':screen()}));raise
    finally:
     if process.poll() is None:process.kill();process.wait()
     os.close(master);os.close(slave)
  row['differences']=[k for k in ['frames','acknowledgements','saved','source','exit','restored'] if row['native'][k]!=row['rust'][k]];results.append(row);OUT.write_text(json.dumps({'version':VERSION,'clock_sha256':hashlib.sha256(CLOCK.read_bytes()).hexdigest(),'observations':results}));print(label,row['differences'],flush=True)
  expected_state = fixed.pop(label)
  for editor in ('native', 'rust'):
    for field, expected in expected_state.items():
      observed = row[editor][field]
      assert observed == expected, ('fixed startup confirmation', label, editor, field, expected, observed)
assert not fixed, ('unused startup confirmation cases', list(fixed))
assert len(results)==61
assert not any(r['differences'] for r in results)
print(f'Startup confirmations: {len(results)} multiple-question Native/Main comparisons passed',flush=True)
