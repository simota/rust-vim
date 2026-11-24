#!/usr/bin/env python3
"""nu/swの実Ex入力と所有者別の値をNativeの全状態へ照合する。"""
import json,os,shutil,subprocess,tempfile
from pathlib import Path
from mapping_reference import native_state
assert subprocess.check_output([shutil.which('vim'),'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[]
for commands in [
 ['set nu'],['set nonu'],['set nu!'],['set nu','set nu!'],['set nu','set nonu','set invnu'],['set nu','set nu&'],
 ['set sw=4'],['set sw=4 sw+=2'],['set sw=4 sw^=3 sw-=2'],['set sw=0'],['set sw=010'],['set sw=0x10'],['set sw=0b10'],['set sw=4 sw&'],['set sw=-2'],['set sw=4 nu','set sw=-2 nonu'],['set nu sw=bad nonu'],
 ['set sw=4 nu','edit! B','set sw=8 nonu','edit! A'],['set sw=4 nu','edit! B','set sw=8 nonu','edit! A','edit! B'],
 ['set sw=4 nu','normal! mA','edit! B','set sw=8 nonu','normal! `A'],
 ['set ic sw=4 nu','edit! B','set noic sw=0 nonu','edit! A'],
]:cases.append({'commands':commands,'keys':''})
for width in ['single','double']:
 for keys in ['lj','vljy','lvyjp','ldj']:
  cases.append({'commands':['set nu ambw='+width], 'keys':keys,'initial':'a'*75+'·Z\nabcdefghijklmnopqrstuvwxyz'})
for width in ['single','double']:
 for keys in ['75lj','75lvyjp','$j','75lvjy']:
  cases.append({'commands':['set nu ambw='+width], 'keys':keys,'initial':'a'*75+'·Z\n'+'0123456789'*9})
cases.append({'commands':['set sw=4','read B','set sw=8','edit! B'],'keys':''})
for setup,change in [('set nu ambw=double','set nonu'),('set nu ambw=double','set ambw=single'),('set nonu ambw=double','set nu'),('set nu ambw=single','set ambw=double')]:
 cases.append({'commands':[setup],'keys':'75ljk:'+change+'\rj','initial':'a'*75+'·Z\n'+'0123456789'*9})
assert len(cases)==42
negative_global_setup = ['set sw=4', 'setglobal sw=-2']
for commands in [
 ['set sw=4', 'setlocal sw=-2'], negative_global_setup,
 negative_global_setup + ['setlocal sw<'], negative_global_setup + ['set sw<'],
 negative_global_setup + ['edit! B'],
 *(negative_global_setup + ['edit! B', command] for command in [
    'set tm?', 'set tm=30', 'set tm&', 'setglobal sw=-3', 'set sw=5', 'set sw&',
    'set all&', 'setlocal all&', 'setglobal all&', 'setglobal sw&', 'setlocal scroll=-2',
 ]),
]:
 cases.append({'commands':commands,'keys':''})
assert len(cases)==58
for scope in ['set','setlocal','setglobal']:
 for value in [-1,0,1,7,20,21]:
  cases.append({'commands':[f'{scope} nuw={value}'],'keys':''})
for commands in [
 ['set nuw=7','setlocal nuw=9','setlocal nuw<'],
 ['set nuw=7','setglobal nuw=21','setlocal nuw<'],
 ['set nuw=7','setglobal nuw=-1','set nuw<'],
 ['set nuw=7','set nuw^=5'],
 ['set nuw=7','set nuw-=8'],
 ['set nuw=7','set nuw&'],
 ['set nuw=7','setlocal nuw=9','edit! B','edit! A'],
 ['set nuw=7','setglobal nuw=9','edit! B','edit! A','edit! B'],
]:
 cases.append({'commands':commands,'keys':''})
observations=[];failures=[];output=Path(os.environ.get('RV_SCOPED_OPTIONS_OBSERVATIONS','/tmp/rust-vim-scoped-options-states.json'))
for index,case in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-scoped-options-state-') as directory:
  root=Path(directory);source=root/'vim-input';other=root/'B';other.write_text('uvwxyz\nfinal\n')
  commands=[command.replace('edit! A','edit! '+str(source)).replace('edit! B','edit! '+str(other)).replace('read B','read '+str(other)) for command in case['commands']]
  keys=''.join(':'+command+'\r' for command in commands)+case['keys'];initial=case.get('initial','abcdef\nnext')
  options=['nu','sw','ic'] if index<58 else ['nu','sw','ic','nuw']
  native=native_state(initial,'',keys,root,observed_options=options,isolated_home=True);native_file=list(source.read_bytes());other_native=list(other.read_bytes());source.write_text(initial+'\n')
  program={'commands':[],'keys':keys+'\x1b','physical_keys':True,'key_delay_ms':10,'observed_options':options};(root/'program.json').write_text(json.dumps(program))
  result=subprocess.run(['target/debug/examples/ex-driver',str(source),str(root/'program.json'),'--commands'],capture_output=True,text=True,timeout=10);assert result.returncode==0,(case,result.stderr)
  rust=json.loads(result.stdout);item={'case':index,'input':case,'native':native,'rust':rust,'native_file':native_file,'rust_file':list(source.read_bytes()),'other_native':other_native,'other_rust':list(other.read_bytes()),'observer_exit':json.loads((root/'observer-exit.json').read_text())};observations.append(item)
  if native!=rust or item['native_file']!=item['rust_file'] or item['other_native']!=item['other_rust']:failures.append(item)
  output.write_text(json.dumps({'observations':observations,'failures':failures},ensure_ascii=False));print('scoped options',index,len(cases),'failures',len(failures),flush=True)
assert len(observations)==len(cases)==84 and not failures,[i['case'] for i in failures]
print(f'scoped options: {len(cases)} complete states, local/global values and original bytes matched')
