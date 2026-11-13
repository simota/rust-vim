#!/usr/bin/env python3
"""端末候補の残入力をシェルACKへ移し、全画面・保存・端末復元をNativeと比較する。"""
import os,pty,fcntl,termios,struct,subprocess,tempfile,select,time,json,errno
from pathlib import Path
output=Path(os.environ.get('RV_TERMCODE_SHELL_ACK_OBSERVATIONS','target/pty-termcode-shell-ack.json'));binary=str(Path('target/debug/rust-vim').resolve());screen=str(Path('target/debug/examples/command-screen').resolve());observations=[]
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[{'name': 'shell whole pending', 'config': b'set <Left>=abcd\nnnoremap a :!true<CR>\n', 'keys': b'a', 'lead': b'', 'suffix': b'\x1b', 'expected': b'abcdef'}, {'name': 'shell retained suffix', 'config': b'set <Left>=abcd\nnnoremap a :!true<CR>\n', 'keys': b'abc', 'lead': b'', 'suffix': b'\x1b', 'expected': b'abcdef'}]
cases.append({'name': 'typed shell', 'config': b'', 'keys': b':!true\r', 'lead': b'', 'suffix': b'\x1b', 'expected': b'abcdef'})
cases.extend([{'name': 'generated x', 'config': b'nnoremap a :!true<CR>x\n', 'keys': b'a', 'suffix': b'\x1b', 'expected': b'bcdef'}, {'name': 'generated Enter', 'config': b'nnoremap a :!true<CR><CR>\n', 'keys': b'a', 'suffix': b'\x1b', 'expected': b'abcdef'}, {'name': 'generated remap', 'config': b'nmap a :!true<CR>Q\nnmap Q x\n', 'keys': b'a', 'suffix': b'\x1b', 'expected': b'bcdef'}, {'name': 'generated noremap', 'config': b'nnoremap a :!true<CR>l\nnmap l x\n', 'keys': b'a', 'suffix': b'\x1b', 'expected': b'abcdef'}, {'name': 'generated Space', 'config': b'nnoremap a :!true<CR><Space>x\n', 'keys': b'a', 'suffix': b'\x1b', 'expected': b'bcdef'}, {'name': 'generated scroll ignored', 'config': b'nnoremap a :!true<CR>bkug\n', 'keys': b'a', 'suffix': b'\x1b', 'expected': b'abcdef'}, {'name': 'generated ack with retained terminal suffix', 'config': b'set <Left>=abcd\nnnoremap a :!true<CR>x\n', 'keys': b'abc', 'suffix': b'\x1b', 'expected': b'bcdef'}, {'name': 'recorded mapping survives generated ack', 'config': b'nnoremap a :!true<CR>x\n', 'keys': b'qra', 'suffix': b'q"rp\x1b', 'expected': b'bacdef'}, {'name': 'generated Ctrl-C response', 'config': b'nnoremap a :!true<CR><C-C>\n', 'keys': b'a', 'suffix': b'\x1b', 'expected': b'abcdef'}, {'name': 'generated Up', 'config': b'nnoremap a :!true<CR><Up>\n', 'keys': b'a', 'suffix': b'\x1b', 'expected': b'abcdef'}, {'name': 'generated PageUp', 'config': b'nnoremap a :!true<CR><PageUp>\n', 'keys': b'a', 'suffix': b'\x1b', 'expected': b'abcdef'}, {'name': 'physical Up', 'config': b'', 'keys': b':!true\r\x1b[A', 'suffix': b'\x1b', 'expected': b'abcdef'}, {'name': 'physical Escape remap', 'config': b'nnoremap <Esc> x\n', 'keys': b':!true\r\x1b', 'suffix': b'', 'expected': b'bcdef'}])
for index,case in enumerate(cases):
 item={key:list(value) if isinstance(value,bytes) else value for key,value in case.items()};observations.append(item)
 expected=case['expected']+b'\nnext\n'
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
    os.write(master,case['keys'])
    until=time.monotonic()+.3
    while time.monotonic()<until:receive()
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
