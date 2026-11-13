#!/usr/bin/env python3
"""Home/Endの標準動作・command cursor・無移動undoを実PTYへ比較する。"""
import os,pty,fcntl,termios,struct,subprocess,tempfile,select,time,json,errno
from pathlib import Path
output=Path(os.environ.get('RV_HOME_END_PTY_OBSERVATIONS','target/home-end-pty.json'));binary=str(Path('target/debug/rust-vim').resolve());screen=str(Path('target/debug/examples/command-screen').resolve());observations=[]
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
variants=[]
for name,end,file in [('Home',False,False),('End',True,False),('S-Home',False,False),('S-End',True,False),('C-Home',False,True),('C-End',True,True),('kHome',False,False),('kEnd',True,False)]:
 variants.append({'name':name,'base':name,'end':end,'normal_file':file,'insert_file':file,'value':b'\x1b[999~','raw':b'\x1b[999~'})
for name,base,end,parameter in [('C-S-Home','Home',False,6),('C-S-End','End',True,6),('C-kHome','kHome',False,5),('C-kEnd','kEnd',True,5),('M-Home','Home',False,3),('T-End','End',True,9)]:
 suffix=b'F' if end else b'H';variants.append({'name':name,'base':base,'end':end,'normal_file':parameter in [5,6],'insert_file':False,'value':b'\x1b[777;*'+suffix,'raw':b'\x1b[777;'+str(parameter).encode()+suffix})
cases=[dict(v,mode=mode) for v in variants for mode in ['normal','insert','command']]
for name in ['End','S-End','C-End']:cases.append(dict(next(v for v in variants if v['name']==name),mode='undo'))
assert len(cases)==45
original=b'alpha beta\n  gamma delta\n  omega tail\n'
for index,case in enumerate(cases):
 item={key:list(value) if isinstance(value,bytes) else value for key,value in case.items()};observations.append(item)
 lines=original.decode().splitlines()
 if case['mode']=='normal':
  row=(2 if case['end'] else 0) if case['normal_file'] else 1
  col=len(lines[row])-1 if case['end'] else 0;lines[row]=lines[row][:col]+lines[row][col+1:]
 elif case['mode']=='insert':
  lines[1]=lines[1][:2]+'X'+lines[1][2:]
  row=(2 if case['end'] else 0) if case['insert_file'] else 1;col=len(lines[row]) if case['end'] else 0;lines[row]=lines[row][:col]+'Y'+lines[row][col:]
 elif case['mode']=='undo':lines[2 if case['insert_file'] else 1]+='X'
 expected=('\n'.join(lines)+'\n').encode()
 for label in ['native','rust']:
  with tempfile.TemporaryDirectory(prefix='rv-home-main-') as directory:
   root=Path(directory);body=root/'body';body.write_bytes(original);config=root/'init';config.write_bytes(b'set <'+case['base'].encode()+b'>='+case['value']+b'\nset t_zz=READY\n')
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
    wait(lambda: ''.join(frame()['grid'][0]).startswith('alpha beta') and complete())
    mode=case['mode'];code=case['raw']
    if mode=='command':
     os.write(master,b'jll:set nu'+(b'\x02' if case['end'] else b'')+code+b'x');report=':set nux' if case['end'] else ':xset nu'
    else:
     if mode=='normal':keys=b'jll'+code+b'x'
     elif mode=='insert':keys=b'jlliX'+code+b'Y\x1b'
     else:keys=(b'GAX' if case['insert_file'] else b'jAX')+code+b'Y\x1bu'
     os.write(master,keys+b':set t_zz?\r');report='t_zz             READY'
    wait(lambda: report in ''.join(frame()['grid'][-1]) and complete());snapshot=frame()
    os.write(master,(b'\x1b' if mode=='command' else b'')+b':wq\r');end=time.monotonic()+10
    while proc.poll() is None:
     assert time.monotonic()<end;receive()
    value={'frame':snapshot,'raw':list(raw),'exit':proc.wait(),'saved':list(body.read_bytes()),'restored':termios.tcgetattr(slave)==before};item[label]=value
    assert value['exit']==0 and value['restored'] and bytes(value['saved'])==expected,(index,label,bytes(value['saved']),expected)
   finally:
    if label not in item:item[label]={'incomplete':True,'raw':list(raw),'frame':frame(),'saved':list(body.read_bytes()),'exit':proc.poll()}
    output.write_text(json.dumps(observations,ensure_ascii=False))
    if proc.poll() is None:proc.kill();proc.wait()
    os.close(master);os.close(slave)
 assert item['native']['frame']==item['rust']['frame'],index
 print(index,case['name'],case['mode'],'frame/cursor/save/TTY matched',flush=True)
