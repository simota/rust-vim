#!/usr/bin/env python3
"""実PTYのNative初期termcodeとtermcap resetをEditorの所有表へ比較する。"""
import ast,errno,fcntl,json,os,pty,re,select,struct,subprocess,tempfile,termios,time
from pathlib import Path

assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
output=Path(os.environ.get('RV_TERMCODE_DEFAULT_OBSERVATIONS','target/termcode-defaults.json'))
def read_table(path):
 rows=re.findall(r'\(\[(\d+), (\d+)\], (b"[^"]*")\)',Path(path).read_text())
 return [(list(map(int,[a,b])),list(ast.literal_eval(value))) for a,b,value in rows]
initial=read_table('crates/rust-vim/src/input/profile.rs');resets=read_table('crates/rust-vim/src/input/reset_profile.rs')
assert len(initial)==67 and len(resets)==188
ascii_resets=[(name,value) for name,value in resets if all(33<=b<=126 for b in name)]
assert len(ascii_resets)==175
observed=[name for name,value in initial]
cases=[{'commands':[],'name':None}]
for pair,value in ascii_resets:
 name='<t_'+''.join(map(chr,pair))+'>'
 for suffix in ['&','&vi','&vim']:
  cases.append({'commands':['set '+name+'=CUSTOM','set '+name+suffix,'set '+name+'?'],'name':pair})
 for commands in [ ['set '+name+'?'], ['set '+name+'=','set '+name+'?'],
                   ['set '+name+'=','set '+name+'&','set '+name+'?'],
                   ['set '+name+'=CUSTOM','set '+name+'&bad','set '+name+'?'] ]:
  cases.append({'commands':commands,'name':pair})
for name,pair in [('<Up>',[107,117]),('<F13>',[70,51]),('<M-x>',[242,248]),('t_zz',[122,122])]:
 for suffix in ['&','&vi','&vim','&bad']:
  cases.append({'commands':['set '+name+'=CUSTOM','set '+name+suffix,'set '+name+'?'],'name':pair})
for name,pair in [('<xup>', [253, 65]), ('<xdown>', [253, 66]), ('<xleft>', [253, 67]), ('<xright>', [253, 68]), ('<xf1>', [253, 57]), ('<xf2>', [253, 58]), ('<xf3>', [253, 59]), ('<xf4>', [253, 60]), ('<xend>', [253, 61]), ('<zend>', [253, 62]), ('<xhome>', [253, 63]), ('<zhome>', [253, 64]), ('<kdel>', [253, 80]), ('<focusgained>', [253, 98]), ('<focuslost>', [253, 99])]:
 for suffix in ['&','&vi','&vim','&bad']:
  cases.append({'commands':['set '+name+'=CUSTOM','set '+name+suffix,'set '+name+'?'],'name':pair})
assert len(cases)==1302
observations=[]
for index,case in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-termdefaults-') as directory:
  root=Path(directory);names=observed.copy()
  if case['name'] is not None and case['name'] not in names:names.append(case['name'])
  body=['set encoding=utf-8','call setline(1,"abc")','let reports=[]']
  for command in case['commands']:
   body+=['let failed=0','redir => captured','try','silent execute '+json.dumps(command,ensure_ascii=False),'catch','let failed=1','endtry','redir END','let captured=trim(captured,"\\n")',"call add(reports,{'failed':failed != 0,'message':failed || empty(captured) ? v:null : captured})"]
  body += ["let result={'reports':reports,'values':[],'text':join(getline(1,'$'),\"\\n\"),'cursor':getpos('.')[1:2]}"]
  for pair in names:
   key=''.join('\\x%02x'%b for b in pair)
   body+=['let value=""','try','let value=getbufvar(bufnr("%"),"&t_'+key+'")','catch','endtry',"call add(result.values,map(range(strlen(value)), 'char2nr(strpart(value,v:val,1),1)'))"]
  body+=['call writefile([json_encode(result)],"'+str(root/'state')+'")','qa!'];(root/'commands.vim').write_text('\n'.join(body)+'\n')
  master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
  proc=subprocess.Popen(['vim','-Nu','NONE','-N','-n','-i','NONE','-T','xterm-256color','-S',str(root/'commands.vim')],stdin=slave,stdout=slave,stderr=slave,env={**os.environ,'TERM':'xterm-256color'});raw=bytearray();end=time.monotonic()+10
  try:
   while proc.poll() is None:
    assert time.monotonic()<end,(index,'Native timeout')
    if select.select([master],[],[],.02)[0]:
     try:raw.extend(os.read(master,65536))
     except OSError as error:
      if error.errno!=errno.EIO:raise
   code=proc.wait();restored=termios.tcgetattr(slave)==before
   assert code==0 and restored,(index,code,bytes(raw[-1000:]))
  finally:
   if proc.poll() is None:proc.kill();proc.wait()
   os.close(master);os.close(slave)
  native=json.loads((root/'state').read_text())
  request={'commands':case['commands'],'names':names,'reports':True,'terminal_profile':True}
  rust=json.loads(subprocess.check_output(['target/debug/examples/terminal-settings-driver'],input=json.dumps(request),text=True,timeout=10))
  item={'case':index,'input':request,'native':native,'rust':rust,'native_exit':code,'native_termios_restored':restored,'native_raw':list(raw)};observations.append(item)
  output.write_text(json.dumps({'observed':len(observations),'expected_cases':len(cases),'observations':observations},ensure_ascii=False))
  assert native==rust,item
  if index%100==0:print('termcode defaults',index,len(cases),'matched',flush=True)
print('Termcode defaults:',len(cases),'initial/reset reports/bytes/text/cursor matched; Native TTY restored')
