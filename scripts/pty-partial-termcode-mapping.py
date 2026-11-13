#!/usr/bin/env python3
"""termcodeの分割到着とraw mappingの優先順をNative実PTYへ比較する。"""
import os,pty,fcntl,termios,struct,subprocess,tempfile,select,time,json,errno
from pathlib import Path
output=Path(os.environ.get('RV_PARTIAL_TERMCODE_OBSERVATIONS','target/pty-partial-termcode-mapping.json'));binary=str(Path('target/debug/rust-vim').resolve());screen=str(Path('target/debug/examples/command-screen').resolve());observations=[]
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[{'name': 'short', 'config': b'set <Left>=al\nnnoremap <Left> 2x\nnnoremap a x\n', 'lead': b'', 'suffix': b'l', 'expected': b'bcdef'}, {'name': 'local', 'config': b'set <Left>=al\nnnoremap <Left> 2x\nnnoremap <buffer> a x\n', 'lead': b'', 'suffix': b'l', 'expected': b'bcdef'}, {'name': 'no raw mapping', 'config': b'set <Left>=al\nnnoremap <Left> 2x\n', 'lead': b'', 'suffix': b'l', 'expected': b'cdef'}, {'name': 'long prefix', 'config': b'set <Left>=al\nnnoremap <Left> 2x\nnnoremap a x\nnnoremap az 2x\n', 'lead': b'', 'suffix': b'l', 'expected': b'cdef'}, {'name': 'nowait', 'config': b'set <Left>=al\nnnoremap <Left> 2x\nnnoremap az 2x\nnnoremap <nowait> a x\n', 'lead': b'', 'suffix': b'l', 'expected': b'bcdef'}, {'name': 'count', 'config': b'set <Left>=al\nnnoremap <Left> 2x\nnnoremap a x\n', 'lead': b'3', 'suffix': b'l', 'expected': b'def'}, {'name': 'insert', 'config': b'set <Left>=al\nnnoremap <Left> 2x\ninoremap a Z\n', 'lead': b'i', 'suffix': b'l\x1b', 'expected': b'Zlabcdef'}, {'name': 'visual', 'config': b'set <Left>=al\nnnoremap <Left> 2x\nxnoremap a d\n', 'lead': b'v', 'suffix': b'l', 'expected': b'bcdef'}]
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
    os.write(master,case['lead']+b'a')
    until=time.monotonic()+.3
    while time.monotonic()<until:receive()
    item[label+'_partial']=frame()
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

 print(index,case['name'],'frame/cursor/save/TTY matched',flush=True)

expected=['bcdef','bcdef','abcdef','abcdef','bcdef','def','Zabcdef','bcdef']
for row,line in zip(observations,expected):assert ''.join(row['native_partial']['grid'][0]).rstrip()==line,(row['name'],line)
def normalized(frame,root):
 import copy
 value=copy.deepcopy(frame)
 substitute='R'*len(root)
 value['grid']=[list(''.join(row).replace(root,substitute)) for row in value['grid']]
 value['footer']=list(''.join(value['footer']).replace(root,substitute))
 return value
for row,line in zip(observations,expected):
 assert ''.join(row['rust_partial']['grid'][0]).rstrip()==line,(row['name'],line)
 assert normalized(row['native_partial'],row['native_root'])==normalized(row['rust_partial'],row['rust_root']),(row['name'],'partial frame')
 assert row['native']['frame']==row['rust']['frame'],(row['name'],'final frame')
print('Split raw input: 8 pairs matched partial/final frames/cursors/save/TTY')
