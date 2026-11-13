#!/usr/bin/env python3
"""名前付き特殊キーの実入力・記録・貼付をNativeの全画面と保存へ比較する。"""
import os,pty,fcntl,termios,struct,subprocess,tempfile,select,time,json,errno
from pathlib import Path
output=Path(os.environ.get('RV_SPECIAL_MAIN_OBSERVATIONS','target/special-keys-pty.json'));binary=str(Path('target/debug/rust-vim').resolve());screen=str(Path('target/debug/examples/command-screen').resolve());observations=[]
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[]
for name in ['Home','S-Home','C-Left','F1','F37','S-F5','xHome','xF1','S-xF1']:
 for mode in ['normal','macro']:
  cases.append({'name':name,'mode':mode,'base':name,'value':b'\x1b[999~','raw':b'\x1b[999~'})
for name,base,value,raw in [('M-Up','Up',b'\x1b[1;*A',b'\x1b[1;3A'),('C-BS','BS',b'\x1b[999;*~',b'\x1b[999;5~'),('T-F1','F1',b'\x1b[1;*P',b'\x1b[1;9P'),('M-S-BS','BS',b'\x1b[999;*~',b'\x1b[999;4~')]:
 for mode in ['normal','macro']:cases.append({'name':name,'mode':mode,'base':base,'value':value,'raw':raw})
cases += [{'name':'S-F5','mode':'macro put','base':'S-F5','value':b'\x1b[999~','raw':b'\x1b[999~','put':b'\x80\xfd\0'}, {'name':'M-S-BS','mode':'macro put','base':'BS','value':b'\x1b[999;*~','raw':b'\x1b[999;4~','put':b'\x80\xfc\0\x80kb'}]
assert len(cases)==28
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
