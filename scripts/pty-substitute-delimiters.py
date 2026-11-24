#!/usr/bin/env python3
"""引用区切りの置換を実本体の全画面・保存・端末復元で比較する。"""
import os,pty,fcntl,termios,struct,subprocess,tempfile,select,time,json,errno
from pathlib import Path
output=Path(os.environ.get('RV_SUBSTITUTE_DELIMITER_MAIN_OBSERVATIONS','target/substitute-delimiters-pty.json'));binary=str(Path('target/debug/rust-vim').resolve());screen=str(Path('target/debug/examples/command-screen').resolve());observations=[]
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[{'name': 'search slash', 'config': b'', 'keys': b'/b\r:s/a/X/\r:s\\/Y/\r', 'suffix': b'', 'expected': b'X Y a b'}, {'name': 'search question', 'config': b'', 'keys': b'?b\r:s/a/X/\r:s\\?Y?\r', 'suffix': b'', 'expected': b'X Y a b'}, {'name': 'substitute ampersand', 'config': b'', 'keys': b'/b\r:s/a/X/\r:s\\&Y&\r', 'suffix': b'', 'expected': b'X b Y b'}, {'name': 'literal bar', 'config': b'', 'keys': b'/b\r:s/a/X/\r:s\\/A|B/\r', 'suffix': b'', 'expected': b'X A|B a b'}, {'name': 'r override', 'config': b'', 'keys': b'/b\r:s/a/X/\r:s\\/Y/r\r', 'suffix': b'', 'expected': b'X b Y b'}, {'name': 'global print context', 'config': b'', 'keys': b'/b\r:s/a/X/g\r:g/b/p\r:%s\\/Y/\r', 'suffix': b'', 'initial': b'a b a b\n a b a b\nnext\n', 'expected': b'X Y X b\n a Y a b'}, {'name': 'print then substitution redraw', 'config': b'', 'keys': b':g/a/p | s/a/Z/\r', 'suffix': b'\x1b\x0c', 'expected': b'Z b a b'}, {'name': 'print then Normal edit redraw', 'config': b'', 'keys': b':g/a/print | normal! A!\r', 'suffix': b'\x1b\x0c', 'expected': b'a b a b!'}]
cases.extend([
    {'name': 'literal Ctrl-V before replacement delimiter', 'config': b'',
     'keys': b':s/a/X\x16\x16/ | s/b/Y/\r', 'suffix': b'', 'expected': b'X\x16 Y a b'},
    {'name': 'literal Ctrl-V as delimiter', 'config': b'',
     'keys': b':s\x16\x16a\x16\x16X\x16\x16 | s/b/Y/\r', 'suffix': b'', 'expected': b'X Y a b'},
    {'name': 'literal LF in replacement', 'config': b'',
     'keys': b':s/a/X\x16\nY/ | s/b/Z/\r', 'suffix': b'', 'expected': b'X\x00Y Z a b'},
    {'name': 'literal LF between substitutions', 'config': b'',
     'keys': b':s/a/X/\x16\ns/b/Y/\r', 'suffix': b'', 'expected': b'X Y a b'},
    {'name': 'literal LF as delimiter', 'config': b'',
     'keys': b':s\x16\na\x16\nX\x16\n | s/b/Y/\r', 'suffix': b'', 'expected': b'X Y a b'},
])
for index,case in enumerate(cases):
 item={key:list(value) if isinstance(value,bytes) else value for key,value in case.items()};observations.append(item)
 expected=case['expected']+b'\nnext\n'
 for label in ['native','rust']:
  with tempfile.TemporaryDirectory(prefix='rv-special-main-') as directory:
   root=Path(directory);item[label+'_root']=str(root);body=root/'body';body.write_bytes(case.get('initial', b'a b a b\nnext\n'));config=root/'init.vim';config.write_bytes(case['config']+b'set t_zz=READY\n')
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
    wait(lambda: ''.join(frame()['grid'][0]).startswith('a b a b') and complete())
    os.write(master,case['keys'])
    until=time.monotonic()+.3
    while time.monotonic()<until:receive()
    item[label+'_partial']=frame();item[label+'_partial_raw']=list(raw)
    os.write(master,case['suffix'])
    if case.get('wait_line'):
     sent=time.monotonic()
     wait(lambda: time.monotonic()-sent>=1.3 and ''.join(frame()['grid'][0]).startswith('a b a b') and complete())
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
