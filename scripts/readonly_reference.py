#!/usr/bin/env python3
"""readonly警告の実CTTY・SIGINTとNative全状態の共通観測。"""
import fcntl,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
VIM=shutil.which('vim')
VERSION=subprocess.check_output([VIM,'--version'],text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
MARKS='ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>'
REGISTERS='"0123456789-abcdefghijklmnopqrstuvwxyz.:/%#'

def native(initial,prelude,command,answer,after,interrupted,root,normal=False,warning_expected=True,capture_setup=False,after_interrupt=''):
 source=root/'source';source.write_text(initial+'\n');master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave);raw=bytearray()
 def own():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
 args=[shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE']
 if capture_setup:
  probe='nnoremap <F12> <Cmd>call writefile([json_encode({"history":undotree(),"now":localtime(),"text":getline(1,"$"),"colon":getreg(":")})], '+json.dumps(str(root/'setup-history.json'))+')<CR>'
  args.extend(['-c',probe])
 p=subprocess.Popen(args+[str(source)],stdin=slave,stdout=slave,stderr=slave,preexec_fn=own,env={**os.environ,'TERM':'xterm-256color'})
 def pump(seconds):
  end=time.monotonic()+seconds
  while time.monotonic()<end:
   if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:raw.extend(os.read(master,65536))
 def wait(predicate):
  end=time.monotonic()+10
  while not predicate():
   if p.poll() is not None:assert predicate(),bytes(raw[-1000:]);return
   assert time.monotonic()<end,bytes(raw[-1000:]);pump(.02)
 try:
  wait(lambda: initial.split('\n')[0].strip().encode() in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw) and not (termios.tcgetattr(slave)[3]&termios.ISIG));os.write(master,b':set ro\r');pump(.08);os.write(master,prelude.encode());pump(.08)
  if capture_setup:
   os.write(master,b'\x1b[24~');wait(lambda:(root/'setup-history.json').exists() and (root/'setup-history.json').read_bytes().endswith(b'\n'))
  offset=len(raw);os.write(master,command.encode() if normal else b':'+command.encode()+b'\r');pump(.08)
  if answer:os.write(master,answer.encode())
  if warning_expected is None:
   pump(.12);warning_expected=b'W10: Warning:' in raw[offset:]
  if warning_expected:
   wait(lambda:b'W10: Warning:' in raw[offset:]);pump(.12)
   assert termios.tcgetattr(slave)[3]&termios.ISIG
   if interrupted:os.write(master,b'\x03')
   wait(lambda:not(termios.tcgetattr(slave)[3]&termios.ISIG));pump(.2)
  else:
   pump(.2)
   assert b'W10: Warning:' not in raw[offset:] and not termios.tcgetattr(slave)[3]&termios.ISIG, (command,bytes(raw[-1000:]))
  if after and not interrupted:os.write(master,after.encode());pump(.15)
  if after_interrupt and interrupted:os.write(master,after_interrupt.encode());pump(.2)
  post_screen=json.loads(subprocess.check_output([str(ROOT/'target/debug/examples/command-screen'),'--full'],input=bytes(raw)))
  result=root/'native.json';expression="{'raw_lines':getline(1,'$'),'cursor':getpos('.')[1:2],'registers':{},'marks':{},'error':v:errmsg,'modified':(&modified ? v:true : v:false),'history':undotree()}"
  query=':let g:state='+expression
  for reg in REGISTERS:query+=' | let g:state.registers['+json.dumps(reg)+']=[getreg('+json.dumps(reg)+'),getregtype('+json.dumps(reg)+'),getreg('+json.dumps(reg)+',1,1)]'
  for mark in 'abcdefghijklmnopqrstuvwxyz'+MARKS:query+=' | let g:state.marks['+json.dumps(mark)+']=getpos('+json.dumps("'"+mark)+')[1:2]'
  query+=" | call writefile([json_encode(g:state)], '"+str(result)+"')\r";os.write(master,query.encode());wait(lambda:result.exists() and result.read_bytes().endswith(b"\n"))
  state=json.loads(result.read_text());state['text']='\n'.join(line.replace('\n','\0') for line in state.pop('raw_lines'))
  for reg,(text,kind,lines) in state['registers'].items():
   if reg not in '.:/%#':text='\n'.join(line.replace('\n','\0') for line in lines)+ ('\n' if kind=='V' else '')
   state['registers'][reg]=[text,kind]
  assert warning_expected == (b'W10: Warning:' in raw[offset:]), (command,warning_expected,bytes(raw[-1000:]))
  if capture_setup:state['setup']=json.loads((root/'setup-history.json').read_text())
  error=state.pop('error');os.write(master,b':qa!\r');wait(lambda:p.poll() is not None);assert p.wait()==0 and termios.tcgetattr(slave)==before
  return state,error,post_screen,list(raw)
 finally:
  if p.poll() is None:p.kill();p.wait()
  os.close(master);os.close(slave)
