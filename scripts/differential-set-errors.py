#!/usr/bin/env python3
"""set失敗前の照会・全診断byte・設定値と停止境界を固定Vimへ照合する。"""
import json, os, subprocess, tempfile
from pathlib import Path
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=['set sw? badoption=x nu','set sw? | set badoption=x | set nu','set shcf? badoption=x','set shcf? sh=~/tool badoption=x','set hi? hi=-1','set hi? hi=10001','set sw? sw=abc','set sw? nosw','set nu? nu=1','set sw? sw?bad','set shcf? noshcf','set sw? <F1>!','set sw? t_zz?','set sw? ambw=bad']
cases += ['set '+word for word in ['badoption=x','badoption=x  nu',r'badoption=a\ b nu','sw=abc','nu=1','noshcf','sw?bad','t_zz?','<M-x>=ABC <M-x>&','<M-x>=ABC <M-x>&bad','<Up>= <Up>?','t_F3?','<M->>=ABC']]
cases += [prefix+word+' | set nu' for prefix in ['set sw? ','set sw? sw? ','set sw? | set ','set sw? sh=~/tool '] for word in ['badoption=x','hi=-1','hi=10001','sw=abc','noshcf','nu=1','ambw=bad','sw?bad','t_zz?']]
assert len(cases)==63
spaced_arguments = [
 'sw \t=4 sw +=2 sw ^=2 sw -=1 sw ?', 'sw :4', 'sw &vim', 'sw <', 'sw !',
 'nu ?', 'nu !', 'nu &vi', 'invnu !', 'nu =1', 'sw = 4 nu', 'sw += 2 nu',
 'sw : abc', 'badoption =4 nu', 'badoption +=4 nu', 'sw \x16=4',
 r'shcf =foo\ bar', 'sh =~/tool sw \x16=4 nu | set sw ?',
]
cases += [f'{scope} {arguments}' for scope in ('set','setlocal','setglobal') for arguments in spaced_arguments]
assert len(cases)==117
cases += ['set sw=4 | '+command for command in [
 'set sw=-2 nu', 'setlocal sw=-2 nu', 'setglobal sw=-2 nu',
 'set sw ^=-2 nu', 'setlocal sw ^=-2 nu', 'setglobal sw ^=-2 nu',
 'setglobal sw=-2 | setlocal sw < nu', 'setglobal sw=-2 | set sw < nu',
]]
cases += ['set tm=-1 nu', 'set report=-1 nu']
output=Path(os.environ.get('RV_SET_ERRORS_OBSERVATIONS','target/set-errors.json'));output.parent.mkdir(parents=True,exist_ok=True);rows=[]
with tempfile.TemporaryDirectory(prefix='rv-set-errors-') as directory:
 root=Path(directory)
 try:
  for index,command in enumerate(cases):
   script=['let failed=0','let exception=""','redir => captured','try','execute '+json.dumps(command),'catch','let failed=1','let exception=v:exception',"echo matchstr(v:exception, 'E[0-9]\\+:.*')",'endtry','redir END']
   values='[&sw,&nu,&hi,'+','.join("map(range(strlen(&"+name+")), 'char2nr(strpart(&"+name+",v:val,1))')" for name in ['shcf','sh','ambw'])+']'
   script += ['call writefile([json_encode(['+values+',failed,exception,captured])],"native.json")','qa!'];source='\n'.join(script)+'\n';(root/'commands.vim').write_text(source)
   native_run=subprocess.run(['vim','-Nu','NONE','-N','-n','-i','NONE','-es','-S','commands.vim'],cwd=root,capture_output=True,timeout=10);assert native_run.returncode==0,(index,native_run.stderr)
   native_raw=(root/'native.json').read_bytes();values,failed,exception,captured=json.loads(native_raw)
   native=[values,bool(failed),list(captured.strip('\n').encode()) or None]
   run=subprocess.run(['target/debug/examples/shell-option-driver',command,'set-errors','--full-message'],capture_output=True,text=True,timeout=10);assert run.returncode==0,(index,run.stderr)
   rust=json.loads(run.stdout)
   rows.append({'case':index,'command':command,'source':source,'native_raw':list(native_raw),'native_exception':exception,'native':native,'rust':rust,'native_exit':native_run.returncode,'rust_exit':run.returncode,'differences':[] if native==rust else ['state']})
   print(index,command,rows[-1]['differences'],flush=True)
 finally:output.write_text(json.dumps(rows))
assert len(rows)==len(cases)==127 and not any(row['differences'] for row in rows),[(row['case'],row['native'],row['rust']) for row in rows if row['differences']]
print(f'Set errors: {len(rows)} complete state/query/diagnostic byte reports matched Vim 8.2',flush=True)
