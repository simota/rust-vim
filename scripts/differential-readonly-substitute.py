#!/usr/bin/env python3
"""readonly置換の完了/実SIGINT中断をNativeの本文・全register/mark・cursor・履歴へ照合する。"""
import fcntl,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
VIM=shutil.which('vim')
VERSION=subprocess.check_output([VIM,'--version'],text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
MARKS='ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>'
REGISTERS='"0123456789-abcdefghijklmnopqrstuvwxyz.:/%#'

def native(initial,prelude,command,answer,after,interrupted,root,normal=False):
 source=root/'source';source.write_text(initial+'\n');master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave);raw=bytearray()
 def own():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
 p=subprocess.Popen([shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE',str(source)],stdin=slave,stdout=slave,stderr=slave,preexec_fn=own,env={**os.environ,'TERM':'xterm-256color'})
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
  wait(lambda: initial.split('\n')[0].strip().encode() in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw) and not (termios.tcgetattr(slave)[3]&termios.ISIG));os.write(master,b':set ro\r');pump(.08);os.write(master,prelude.encode());pump(.08);offset=len(raw);os.write(master,command.encode() if normal else b':'+command.encode()+b'\r');pump(.08)
  if answer:os.write(master,answer.encode())
  wait(lambda:b'W10: Warning:' in raw[offset:]);pump(.12)
  assert termios.tcgetattr(slave)[3]&termios.ISIG
  if interrupted:os.write(master,b'\x03')
  wait(lambda:not(termios.tcgetattr(slave)[3]&termios.ISIG));pump(.2)
  if after and not interrupted:os.write(master,after.encode());pump(.15)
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
  error=state.pop('error');os.write(master,b':qa!\r');wait(lambda:p.poll() is not None);assert p.wait()==0 and termios.tcgetattr(slave)==before
  return state,error,post_screen,list(raw)
 finally:
  if p.poll() is None:p.kill();p.wait()
  os.close(master);os.close(slave)

CASES=[]
def add(prelude,command,answer='',after='',initial='aba\nba'):
 for interrupted in [False,True]:CASES.append(dict(initial=initial,prelude=prelude,command=command,answer=answer,after=after,interrupted=interrupted,normal=False))
# 先行16入力を先頭へ保持する。
for prelude in ['', 'G']:
 for command,answer in [('%s/a/A/g',''),(r'%s/a\nb/Z/g',''),(r'%s/\n//',''),('%s/a/Z/gc','yq')]:add(prelude,command,answer)
for command,answer in [('%s/a/A/g',''),(r'%s/a\nb/Z/g',''),(r'%s/\n//',''),('%s/a/Z/gc','yq')]:add('yyG',command,answer)
add('G','%s/a/a/g')
for answer,after in [('a',''),('l',''),('ny','n')]:add('yyG','%s/a/Z/gc',answer,after)
add('yyG',r'%s/a/A\rB/gc','y','q')
add('G',r'%s/a/\r/g')
add('G','%s/a/A/g',initial='  aba\nba')
add(':set noro\r:s/b/Q/\ru:set ro\r','s/a/~X/')
for command in ['&','&&','~']:add(':set noro\r:s/a/Z/g\ru:set ro\r',command)
for command in ['x','i','a','I','A','o','O','u','\x12','g-']:CASES.append(dict(initial='aba\nba',prelude='',command=command,answer='',after='',interrupted=True,normal=True))
add('yyG',r'%s/a/A\rB\rC/g')
add('yyG',r'%s/a/A\rB\rC/gc','y','q')
assert len(CASES)==60
rows=[]
output=ROOT/'target/readonly-substitute-differential.json'
failures=[]
for index,case in enumerate(CASES):
 with tempfile.TemporaryDirectory(prefix='rv-w10-sub-state-') as directory:
  root=Path(directory)
  reference,error,screen,raw=native(root=root,**case)
  native_history=reference['history'];reference['history']={k:native_history[k] for k in ['seq_cur','seq_last','save_cur','save_last']}
  payload=case['command'] if case['normal'] else ':'+case['command']+'\r'
  keys=':set ro\r'+case['prelude']+payload+case['answer']+(case['after'] if not case['interrupted'] else '')
  program={'commands':[],'startup_cursor':True,'keys':keys,'physical_keys':True,'setup_as_keys':True,'key_delay_ms':10,'interrupt_readonly_warning':case['interrupted'],'observed_registers':'.:/%#','observed_marks':MARKS,'observe_modified':True,'time_steps':{}}
  plan=root/'program';plan.write_text(json.dumps(program));actual=json.loads(subprocess.check_output([str(ROOT/'target/debug/examples/ex-driver'),str(root/'source'),str(plan),'--commands'],text=True,timeout=10));actual['history']={k:actual['history'][k] for k in reference['history']}
  differences=[key for key in reference if reference[key]!=actual[key]]
  row={'input':case,'native':reference,'rust':actual,'native_error':error,'native_history':native_history,'native_post_screen':screen,'native_raw':raw,'differences':differences};rows.append(row)
  assert (root/'source').read_bytes()==(case['initial']+'\n').encode()
  if differences:
   failures.append(row)
   if len(failures)==1:(ROOT/'target/readonly-substitute-first-failure.json').write_text(json.dumps(row,ensure_ascii=False,indent=2))
  output.write_text(json.dumps({'vim_version':VERSION,'observations':rows,'failures':failures},ensure_ascii=False,separators=(',',':')))
  if index%5==0 or differences:print('readonly substitution',index+1,'/',len(CASES),'differences',differences,flush=True)
assert len(rows)==60
assert not failures,[(r['input'],r['differences']) for r in failures]
print('Readonly substitution: 60 full states/modified/undo counters/source bytes matched',flush=True)
