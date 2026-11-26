#!/usr/bin/env python3
"""短/長出力のmore/nomore ACKを物理・生成入力の全画面と独立保存で比較する。"""
import os,pty,fcntl,termios,struct,subprocess,tempfile,select,time,json,errno
from pathlib import Path
output=Path(os.environ.get('RV_MORE_ACK_OBSERVATIONS','target/more-ack-pty.json'));binary=str(Path('target/debug/rust-vim').resolve());screen=str(Path('target/debug/examples/command-screen').resolve());observations=[]
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[]
for more in [True,False]:
 for source in ['typed','map','noremap']:
  for name,physical,rhs in [('back',b'b',b'b'),('up',b'k',b'k'),('arrow',b'\x1b[A',b'<Up>')]:
   config=b'set more\n' if more else b'set nomore\n'
   if source=='typed':
    keys=b'G:!true\r'+physical
   else:
    config+=(b'nmap a ' if source=='map' else b'nnoremap a ')+b':!true<CR>'+rhs+b'\n'
    keys=b'Ga'
   cases.append({'name':str(more)+'-'+source+'-'+name,'more':more,'config':config,'keys':keys,'suffix':b'x','expected':b'abcdef\next\n' if more else b'bcdef\nnext\n'})
assert len(cases)==18
# 元18入力を先頭に保持し、子が端末へ直接60行出す交差を追加する。
for original in list(cases):
 case=dict(original)
 case['name']='long-'+case['name']
 case['config']=case['config'].replace(b':!true',b':!seq 1 60')
 case['keys']=case['keys'].replace(b':!true',b':!seq 1 60')
 cases.append(case)
assert len(cases)==36
for index,case in enumerate(cases):
 item={key:list(value) if isinstance(value,bytes) else value for key,value in case.items()};observations.append(item)
 expected=case['expected']
 for label in ['native','rust']:
  with tempfile.TemporaryDirectory(prefix='rv-special-main-') as directory:
   root=Path(directory);item[label+'_root']=str(root);body=root/'body';body.write_bytes(b'abcdef\nnext\n');config=root/'init.vim';config.write_bytes(case['config']+b'set t_zz=READY\n')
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
    command_start=len(raw)
    os.write(master,case['keys'])
    until=time.monotonic()+.3
    while time.monotonic()<until:receive()
    # 外部コマンドが終了してから、応答前または画面復帰後を採取する。
    prompt=b'Press ENTER or type command to continue'
    wait(lambda: raw.find(prompt,command_start)!=-1)
    if not case['more']:
     prompt_end=raw.find(prompt,command_start)+len(prompt)
     def returned_to_editor():
      entered=raw.find(b'\x1b[?1049h',prompt_end)
      return 0<=entered<raw.rfind(b'\x1b[?25h') and complete()
     wait(returned_to_editor)
    item[label+'_partial']=frame();item[label+'_partial_raw']=list(raw)
    os.write(master,case['suffix'])
    if case.get('wait_line'):
     sent=time.monotonic()
     wait(lambda: time.monotonic()-sent>=1.3 and ''.join(frame()['grid'][0]).startswith('abcdef') and complete())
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

 assert item['native']['frame']==item['rust']['frame'], (index,'final frame')
 assert item['native_partial']==item['rust_partial'], (index,'partial frame')
 print(index,case['name'],'frame/cursor/save/TTY matched',flush=True)

for row in observations:
 print(row['name'], 'partial frames equal', row['native_partial']==row['rust_partial'])
