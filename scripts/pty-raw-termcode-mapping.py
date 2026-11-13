#!/usr/bin/env python3
"""raw mappingとtermcode候補の優先順・timeout・記録をNative実PTYへ比較する。"""
import os,pty,fcntl,termios,struct,subprocess,tempfile,select,time,json,errno
from pathlib import Path
output=Path(os.environ.get('RV_RAW_TERM_MAPPING_OBSERVATIONS','target/raw-termcode-mapping-pty.json'));binary=str(Path('target/debug/rust-vim').resolve());screen=str(Path('target/debug/examples/command-screen').resolve());observations=[]
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[
 {'name':'raw DEL wins','config':b'nnoremap <BS> x\nnnoremap <C-?> 2x\n','keys':b'\x7f','expected':b'cdef'},
 {'name':'raw prefix fails','config':b'nnoremap <BS> x\nnnoremap <C-?>z 2x\n','keys':b'\x7fl','expected':b'bcdef'},
 {'name':'raw prefix timeout','config':b'nnoremap <BS> x\nnnoremap <C-?>z 2x\n','keys':b'\x7f','expected':b'abcdef','wait_line':True},
 {'name':'partial raw mapping','config':b'set <Left>=al\nnnoremap a x\nnnoremap <Left> 2x\n','keys':b'al','expected':b'bcdef'},
 {'name':'decoded remap','config':b'set <Left>=al\nnnoremap <Left> 2x\n','keys':b'al','expected':b'cdef'},
 {'name':'full raw mapping','config':b'set <Left>=al\nnnoremap al x\nnnoremap <Left> 2x\n','keys':b'al','expected':b'cdef'},
 {'name':'raw macro put','config':b'nnoremap <BS> 2x\nnnoremap <C-?> x\n','keys':b'qa\x7fq@a"ap','expected':b'c\x7fdef'},
]
for name, code, commands, expected in [
 ('short', 'al', 'nnoremap a x', 'bcdef'),
 ('failed longer', 'al', 'nnoremap a x\nnnoremap az x', 'cdef'),
 ('unrelated', 'al', 'nnoremap a x\nnnoremap bz x', 'bcdef'),
 ('local failed', 'al', 'nnoremap a x\nnnoremap <buffer> az x', 'cdef'),
 ('global failed', 'al', 'nnoremap <buffer> a x\nnnoremap az x', 'cdef'),
 ('nowait whole', 'al', 'nnoremap az x\nnnoremap <nowait> a x', 'cdef'),
 ('longer common', 'abc', 'nnoremap ab x\nnnoremap abz x', 'cdef'),
 ('shorter common', 'abc', 'nnoremap ab x\nnnoremap axz x', 'bcdef'),
 ('unicode failed', 'λl', 'nnoremap λ x\nnnoremap λz x', 'cdef'),
 ('unicode short', 'λl', 'nnoremap λ x', 'bcdef'),
]:
 cases.append({'name':name, 'config':('set <Left>='+code+'\nnnoremap <Left> 2x\n'+commands+'\n').encode(),
               'keys':(code+'\x1b').encode(), 'expected':expected.encode()})
assert len(cases)==17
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
    os.write(master,case['keys'])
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
 assert item['native']['frame']==item['rust']['frame'],index
 print(index,case['name'],'frame/cursor/save/TTY matched',flush=True)
