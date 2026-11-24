#!/usr/bin/env python3
"""rawキー名境界とT修飾の実入力・記録・貼付をNativeの全画面と保存へ比較する。"""
import os,pty,fcntl,termios,struct,subprocess,tempfile,select,time,json,errno
from pathlib import Path
output=Path(os.environ.get('RV_MAP_LEXER_MAIN_OBSERVATIONS','target/mapping-key-lexer-pty.json'));binary=str(Path('target/debug/rust-vim').resolve());screen=str(Path('target/debug/examples/command-screen').resolve());observations=[]
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[]
for pair in ['>;', ';>', '>>', 'ÿ', '©', 'é']:
 for prefix in ['', 'M-', 'T-']:
  for mode in ['normal', 'macro']:
   cases.append({'name':prefix+'t_'+pair,'mode':mode,'base':'t_'+pair,'value':b'\x1b[999;*~','raw':b'\x1b[999;'+str({'':1,'M-':3,'T-':9}[prefix]).encode()+b'~'})
cases.append({'name':'T-F1','mode':'macro put','base':'F1','value':b'\x1b[1;*P','raw':b'\x1b[1;9P','put':bytes([128,252,16,128,107,49])})
cases.append({'name':'T-t_>;','mode':'macro put','base':'t_>;','value':b'\x1b[999;*~','raw':b'\x1b[999;9~','put':bytes([128,252,16,128,62,59])})
assert len(cases)==38
for index,case in enumerate(cases):
 item={key:list(value) if isinstance(value,bytes) else value for key,value in case.items()};observations.append(item)
 expected=(b'bcdef' if case['mode']=='normal' else b'cdef')+b'\nnext\n'
 if 'put' in case:expected=b'c'+case['put']+b'def\nnext\n'
 for label in ['native','rust']:
  with tempfile.TemporaryDirectory(prefix='rv-special-main-') as directory:
   root=Path(directory);body=root/'body';body.write_bytes(b'abcdef\nnext\n');config=root/'init.vim';config.write_bytes(b'set <'+case['base'].encode()+b'>='+case['value']+b'\n' + b'nnoremap <'+case['name'].encode()+b'> x\nset t_zz=READY\n')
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
    keys=case['raw'] if case['mode']=='normal' else b'qa'+case['raw']+b'q@a'+(b'"ap' if 'put' in case else b'')
    os.write(master,keys+b':set t_zz?\r')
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
 assert item['native']['frame']==item['rust']['frame'],index
 print(index,case['name'],case['mode'],'frame/cursor/save/TTY matched',flush=True)
