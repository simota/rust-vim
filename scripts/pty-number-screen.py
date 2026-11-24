#!/usr/bin/env python3
"""Native内部screenstringとRootの全本文セル・cursorを比較する。"""
import fcntl,json,os,pty,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
cases=[]
for width in ['single','double']:
 for text,keys in [('abcdef\nnext','lj'),('a'*79+'Z','$'),('a'*75+'·Z','75l'),('·····\tX\nabcdefghijklmnopqrstuvwxyz','6lj'),('日·Ωx','ll')]:
  cases.append({'text':text,'steps':[{'width':width,'number':True,'keys':keys}]})
for lines in [999,1000]:
 cases.append({'text':'\n'.join('abc' for _ in range(lines)),'steps':[{'width':'single','number':True,'keys':''}]})
for number in [False,True]:
 cases.append({'text':'·'*3000+'Z','steps':[{'width':'double','number':number,'keys':'$'},{'width':'double','number':not number,'keys':''}]})
for numberwidth in [1, 2, 7, 20]:
 for text, keys in [('a'*79+'Z', '$'), ('\n'.join('abc' for _ in range(1000)), 'j')]:
  cases.append({'text':text,'steps':[{'width':'single','number':True,'numberwidth':numberwidth,'keys':keys}]})
for numberwidth in [1, 9]:
 cases.append({'text':'日'*300+'Z','steps':[{'width':'double','number':True,'keys':'$'},
               {'width':'double','number':True,'numberwidth':numberwidth,'keys':''}]})
for cols, numberwidth, count, keys in [
    (12, 11, 3, ''), (12, 12, 3, ''), (12, 20, 3, ''),
    (16, 16, 3, 'j'), (16, 17, 3, 'j'), (16, 20, 3, ''),
    (16, 16, 100, '50G'), (16, 17, 100, 'G'), (16, 18, 100, 'G'),
]:
 cases.append({'cols':cols,'text':'\n'.join(['alpha']*count),
               'steps':[{'width':'single','number':True,'numberwidth':numberwidth,'keys':keys}]})
for text, keys in [('', ''), ('\nalpha\nnext', 'j'), ('alpha\n\n', 'G')]:
 cases.append({'cols':16,'text':text,
               'steps':[{'width':'single','number':True,'numberwidth':16,'keys':keys}]})
observations=[];failures=[];output=Path(os.environ.get('RV_NUMBER_SCREEN_OBSERVATIONS','/tmp/rust-vim-number-screen.json'))
for index,case in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-number-screen-') as directory:
  root=Path(directory);source=root/'input';source.write_text(case['text']+'\n');state=root/'state';script=root/'observe.vim'
  cols=case.get('cols',80)
  lines=[]
  for step in case['steps']:
   lines+=['set nu' if step['number'] else 'set nonu','set ambw='+step['width']]
   if 'numberwidth' in step:lines+=['set nuw='+str(step['numberwidth'])]
   if step['keys']:lines+=['normal! '+step['keys']]
  lines+=['redraw!',f'let screen = map(range(1,23), {{_, r -> map(range(1,{cols}), {{_, c -> screenstring(r,c)}})}})',f'call writefile([json_encode({{"grid":screen,"cursor":[wincol()-1,winline()-1]}})],"{state}")','qa!'];script.write_text('\n'.join(lines)+'\n')
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,cols,0,0));before=termios.tcgetattr(slave);process=subprocess.Popen([shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE',str(source),'-S',str(script)],stdin=slave,stdout=slave,stderr=slave,env={**os.environ,'TERM':'xterm-256color'});raw=bytearray()
  try:
   deadline=time.monotonic()+10
   while process.poll() is None:
    assert time.monotonic()<deadline
    if select.select([master],[],[],.02)[0]:raw.extend(os.read(master,65536))
   assert process.wait()==0 and termios.tcgetattr(slave)==before
   native=json.loads(state.read_text());rust=json.loads(subprocess.check_output(['target/debug/examples/ambiwidth-screen'],input=json.dumps(case),text=True,timeout=10));item={'case':index,'input':case,'native':native,'rust':rust,'native_raw':list(raw),'terminal_restored':True};observations.append(item)
   if native!=rust:failures.append(item)
   output.write_text(json.dumps({'observations':observations,'failures':failures},ensure_ascii=False));print('number screen',index,'matched',native==rust,flush=True)
  finally:
   if process.poll() is None:process.kill();process.wait()
   os.close(master);os.close(slave)
assert len(observations)==36 and not failures,[i['case'] for i in failures]
print('number: 36 complete body grids/cursors and terminal restoration matched')
