#!/usr/bin/env python3
"""Ex設定→Engineの名前順→termcode認識をNativeのgetcharstrへ照合する。"""
import fcntl,json,os,pty,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
vim=os.environ.get('RV_REFERENCE_VIM',shutil.which('vim'));assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
driver=str(Path('target/debug/examples/named-input-driver').resolve());output=Path(os.environ.get('RV_NAMED_INPUT_OBSERVATIONS','/tmp/rust-vim-named-input.json'));observations=[]
cases=[]
def add(defaults,commands,keys,expire=0):cases.append({'defaults':[[list(name),list(value)] for name,value in defaults],'commands':commands,'keys':list(keys),'expire':expire})
add([(b'aa',b'AB')],['set t_aa=CD'],b'ABCD')
add([(b'aa',b'AB')],['set t_aa='],b'AB')
add([(b'aa',b'AB')],['set t_zz=AB'],b'AB')
add([(b'zz',b'ABC')],['set t_aa=AB'],b'ABC')
add([(b'aa',b'ABC')],['set t_zz=AB'],b'ABC')
add([(b'K1',b'AB')],['set t_kh=AB'],b'AB')
add([(b'K1',b'AB')],['set t_zz=AB'],b'AB')
add([],['set <M-y>=\x1bx','set <M-x>=\x1bx'],b'\x1bx')
add([],['set <M-y>=\x1bx','set <M-x>=\x1bxy'],b'\x1bxy')
add([],['set <M-y>=\x1bx','set <M-x>=\x1bxy'],b'\x1bxyz',2)
for pattern,stem in [(b'\x1bO*Z',b'\x1bO'),(b'\x1b[5;*Z',b'\x1b[5;'),(b'\x1b[@;*Z',b'\x1b[1;')]:
 for number in ['0',*[str(n) for n in range(1,18)],'-1','2;9','-2147483648','2147483647','999999999999999999999']:
  add([(b'aa',pattern)],[],stem+number.encode()+b'Z')
 add([(b'aa',pattern)],[],pattern)
 add([(b'aa',pattern)],[],(b'\x1b[Z' if b'@' in pattern else pattern.replace(b';*',b'').replace(b'*',b'')))
 add([(b'aa',pattern)],[],stem+b'12Z',len(stem)+2)
for index,case in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-named-input-') as directory:
  root=Path(directory);script=root/'observer.vim';ready=root/'ready';state=root/'state';q=lambda s:"'"+s.replace("'","''")+"'";hexstring=lambda data:'"'+''.join('\\x%02x'%b for b in data)+'"'
  body=['let results=[]']
  for name,value in case['defaults']:body.append('call setbufvar(bufnr("%"),'+hexstring(b'&t_'+bytes(name))+','+hexstring(value)+')')
  body += ['execute '+q(c) for c in case['commands']]
  body += ['call writefile(["ready"],'+q(str(ready))+')','while 1','let c=getcharstr()','if c==nr2char(4) | break | endif','call add(results,{"chars":str2list(c,1)})','endwhile','call writefile([json_encode(results)],'+q(str(state))+')','qa!'];script.write_text('\n'.join(body)+'\n')
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave);raw=bytearray();proc=subprocess.Popen([vim,'-Nu','NONE','-N','-n','-i','NONE','-S',str(script)],stdin=slave,stdout=slave,stderr=slave,env={**os.environ,'TERM':'xterm-256color'})
  def pump():
   if select.select([master],[],[],.01)[0]:raw.extend(os.read(master,65536))
  try:
   end=time.monotonic()+10
   while not ready.exists():assert proc.poll() is None and time.monotonic()<end;pump()
   keys=bytes(case['keys']);prefix=case['expire']
   if prefix:
    os.write(master,keys[:prefix]);end=time.monotonic()+10
    while struct.unpack('i',fcntl.ioctl(slave,termios.FIONREAD,struct.pack('i',0)))[0]:assert proc.poll() is None and time.monotonic()<end;pump()
    end=time.monotonic()+1.2
    while time.monotonic()<end:pump()
    os.write(master,keys[prefix:]+b'\x04')
   else:os.write(master,keys+b'\x04')
   end=time.monotonic()+10
   while proc.poll() is None:assert time.monotonic()<end;pump()
   row={**case,'native':json.loads(state.read_text()),'exit':proc.wait(),'termios_restored':termios.tcgetattr(slave)==before,'raw':list(raw),'rust':[]};observations.append(row)
   assert row['exit']==0 and row['termios_restored'] and b'Error detected' not in raw,row
   for bytewise in [False,True]:
    chunks=([[byte] for byte in keys[:prefix]] if bytewise else [list(keys[:prefix])])+[None]+([[byte] for byte in keys[prefix:]] if bytewise else [list(keys[prefix:])]) if prefix else ([[byte] for byte in keys] if bytewise else [list(keys)])
    result=subprocess.run([driver],input=json.dumps({'defaults':case['defaults'],'commands':case['commands'],'chunks':chunks}),capture_output=True,text=True,timeout=10);assert result.returncode==0,result.stderr
    rust=json.loads(result.stdout);row['rust'].append({'chunks':chunks,**rust});output.write_text(json.dumps(observations,ensure_ascii=False,indent=2));assert rust['events']==row['native'] and not rust['pending'][-1],row
   print('named input',index+1,len(cases),'matched',flush=True)
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
print('Named input: Native settings/priority/modifier keys matched',len(observations))
