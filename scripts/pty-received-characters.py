#!/usr/bin/env python3
"""物理文字modifierのprimary/mergeと記録中の画面をNative実PTYへ比較する。"""
import os,pty,fcntl,termios,struct,subprocess,tempfile,select,time,json,errno
from pathlib import Path
output=Path(os.environ.get('RV_RECEIVED_CHAR_MAIN_OBSERVATIONS','target/received-character-pty.json'));binary=str(Path('target/debug/rust-vim').resolve());screen=str(Path('target/debug/examples/command-screen').resolve());observations=[]
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[]
for name,character,parameter in [('S-a',97,2),('S-1',49,2),('T-a',97,9),('C-S-a',97,6),('M-S-a',97,4),('C-M-a',97,7)]:
 for macro in [False, True]:
  raw=b'\x1b[999;'+str(parameter).encode()+b'~'
  keys=(b'qa'+raw+b'q@a') if macro else raw
  config=b'set <Char-'+str(character).encode()+b'>=\x1b[999;*~\nnnoremap <'+name.encode()+b'> x\n'
  cases.append({'name':name+(' macro' if macro else ''),'config':config,'keys':keys,'expected': (b'aq@abcdef' if macro else b'abcdef') if name=='S-a' else ((b'cdef' if macro else b'bcdef') if name in ['S-1','T-a','C-M-a'] else b'abcdef')})
assert len(cases)==12
for index,case in enumerate(cases):
 item={key:list(value) if isinstance(value,bytes) else value for key,value in case.items()};observations.append(item)
 expected=case['expected']+b'\nnext\n'
 for label in ['native','rust']:
  with tempfile.TemporaryDirectory(prefix='rv-special-main-') as directory:
   root=Path(directory);body=root/'body';body.write_bytes(b'abcdef\nnext\n');config=root/'init.vim';config.write_bytes(case['config']+b'set t_zz=READY\n')
   args=(['vim','--noplugin','-N','-n','-i','NONE','-u',str(config)] if label=='native' else [binary,'-u',str(config)])+[str(body)]
   master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave);proc=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,env={**os.environ,'TERM':'xterm-256color'});raw=bytearray()
   def receive():
    if select.select([master],[],[],.02)[0]:
     try:raw.extend(os.read(master,65536))
     except OSError as error:
      if error.errno!=errno.EIO:raise
   def frame():return json.loads(subprocess.check_output([screen,'--full'],input=bytes(raw)))
   def complete():return raw.rfind(b'\x1b[?25h')>raw.rfind(b'\x1b[?25l')
   def wait(predicate):
    end=time.monotonic()+10
    while not predicate():
     if proc.poll() is not None:
      assert predicate(),(index,label,'timeout',raw[-1200:])
      return
     assert time.monotonic()<end,(index,label,'timeout',raw[-1200:]);receive()
   try:
    wait(lambda: ''.join(frame()['grid'][0]).startswith('abcdef') and complete())
    os.write(master,case['keys']+b'\x1b')
    if case['name'] in ['S-a macro','S-A macro']:
     text='aq@abcdef' if case['name']=='S-a macro' else 'abcdefq@a'
     wait(lambda: ''.join(frame()['grid'][0]).startswith(text) and ''.join(frame()['grid'][-1]).rstrip()=='recording @a' and complete())
     item[label+'_before_stop']=frame()
     os.write(master,b'q')
    if case.get('wait_line'):wait(lambda: ''.join(frame()['grid'][0]).startswith('bcdef') and complete())
    os.write(master,b':set t_zz?\r')
    wait(lambda: 't_zz             READY' in ''.join(frame()['grid'][-1]) and complete());snapshot=frame()
    os.write(master,b':wq\r');end=time.monotonic()+10
    while proc.poll() is None:
     assert time.monotonic()<end;receive()
    value={'frame':snapshot,'raw':list(raw),'exit':proc.wait(),'saved':list(body.read_bytes()),'restored':termios.tcgetattr(slave)==before};item[label]=value
    assert value['exit']==0 and value['restored'] and bytes(value['saved'])==expected,(index,label,value['exit'],bytes(value['saved']),expected)
   finally:
    if label not in item:item[label]={'incomplete':True,'raw':list(raw),'frame':frame(),'saved':list(body.read_bytes()),'exit':proc.poll()}
    output.write_text(json.dumps(observations,ensure_ascii=False))
    if proc.poll() is None:proc.kill();proc.wait()
    os.close(master);os.close(slave)
 assert item['native']['frame']==item['rust']['frame']
 if 'native_before_stop' in item:assert item['native_before_stop']==item['rust_before_stop']
 print(index,case['name'],'frame/cursor/save/TTY matched',flush=True)
