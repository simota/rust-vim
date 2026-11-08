#!/usr/bin/env python3
"""入力termcodeの設定を固定Nativeの格納byte・失敗・本文保持へ比較する。"""
import json,os,shutil,subprocess,tempfile
from pathlib import Path
vim=os.environ.get('RV_REFERENCE_VIM',shutil.which('vim'))
assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
driver=str(Path('target/debug/examples/terminal-settings-driver').resolve())
output=Path(os.environ.get('RV_TERMINAL_SETTING_OBSERVATIONS','/tmp/rust-vim-terminal-settings.json'));observations=[]
names=[([242,248],'<M-x>'),([242,249],'<M-y>'),([242,137],'<M-Tab>'),([242,141],'<M-CR>'),([242,255],'<M-Char-127>'),([242,24],'<C-X>'),([242,65],'<Char-65>'),([107,117],'<Up>'),([107,66],'<S-Tab>'),([107,49],'<F1>'),([70,50],'<F12>'),([122,122],'t_zz'),([63,45],'t_?-'),([62,59],'<t_>;>'),([242,27],'<Esc>'),([242,10],'<NL>'),([242,32],'<Space>'),([242,60],'<lt>'),([242,124],'<Bar>'),([242,92],'<Bslash>')]
queries=names+[([242,97],'<Char-97>')]

cases=['set <M-x>=ABC','set <M-x>=','set <M-x>+=DEF','set <M-x>^=DEF','set <M-x>-=A','set <M-x>&','set <M-x>!','set <M-BS>=ABC','set <M-Tab>=ABC','set <M-CR>=ABC','set <M-Char-127>=ABC','set t_zz=ABC','set t_zz=','set <Up>=ABC','set <Char-65>=ABC','set <C-X>=ABC']
for pair,name in names:
 for operator in ['=',':','+=','^=','-=']:
  for value in ['ABC','\x1bx',r'\ex',r'a\ b','日本語$HOME']:
   cases.append('set '+name+operator+value)
cases += ['set <M-x>=OK bogus=3 <M-y>=FAIL','set <M-λ>=ABC','set <Unknown>=ABC','set <M-x=ABC']
for pair,name in names:
 for operator in ['=',':','+=','^=','-=']:
  cases.append('set '+name+operator+'a\\\tB')

cases += ['set <a>=ABC','set <A>=ABC','set <f>=ABC','set <F>=ABC','set <Char-97>=ABC']

for command in cases:
 with tempfile.TemporaryDirectory(prefix='rust-vim-terminal-setting-') as directory:
  root=Path(directory);script=root/'commands.vim';result=root/'result.json'
  body=['call setline(1,"abc")','set <M-x>=OLD','let command_error=""','try',command,'catch','let command_error=v:exception','endtry','let result={"error":command_error,"values":[],"text":join(getline(1,"$"),"\\n"),"cursor":getpos(".")[1:2]}']
  for pair,name in queries:
   body += ['let value=""','try','let value=getbufvar(bufnr("%"),"&t_'+''.join('\\x%02x'%b for b in pair)+'")','catch','endtry',"call add(result.values,map(range(strlen(value)), 'char2nr(strpart(value,v:val,1),1)'))"]
  body += ['call writefile([json_encode(result)],"'+str(result)+'")','qa!'];script.write_text('\n'.join(body)+'\n')
  native_process=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(script)],capture_output=True,timeout=10)
  if not result.exists():
   Path('/tmp/rust-vim-terminal-settings-failed-native.vim').write_bytes(script.read_bytes())
   Path('/tmp/rust-vim-terminal-settings-failed-native-output.json').write_text(json.dumps({'exit':native_process.returncode,'stdout':list(native_process.stdout),'stderr':list(native_process.stderr)}))
  native=json.loads(result.read_text());native['error']=bool(native['error'])
  root_process=subprocess.run([driver],input=json.dumps({'commands':['set <M-x>=OLD',command],'names':[pair for pair,name in queries]}),capture_output=True,text=True,timeout=10);assert root_process.returncode==0,root_process.stderr
  rust=json.loads(root_process.stdout);rust['error']=bool(rust['error'])
  row={'command':command,'native':native,'rust':rust,'native_exit':native_process.returncode,'native_stdout':list(native_process.stdout),'native_stderr':list(native_process.stderr)};observations.append(row);output.write_text(json.dumps(observations,ensure_ascii=False,indent=2))
  assert native_process.returncode==0 and native==rust,row
  if len(observations)%25==0:print('terminal settings',len(observations),len(cases),flush=True)
print('Terminal settings: Native bytes/errors/text/cursor matched',len(observations))
