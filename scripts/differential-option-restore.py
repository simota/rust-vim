#!/usr/bin/env python3
"""setの<によるGlobal復元・対象所有者・照会と診断を固定Vimへ照合する。"""
import json,os,subprocess,tempfile
from pathlib import Path
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
commands=['set','setlocal','setglobal']
names=['nu','sw','ic','ro','bin','sh','hi','more']
cases=['setglobal sw=3 | setlocal sw=7 | '+command+' sw<' for command in commands]
cases += ['setglobal nu | setlocal nonu | '+command+' nu<' for command in commands]
for name in names:
 if name in ['nu','ic','ro','bin','more']:setup='setglobal no'+name+' | setlocal '+name
 elif name=='sw':setup='setglobal sw=4 | setlocal sw=6'
 elif name=='hi':setup='setglobal hi=9 | setlocal hi=4'
 else:setup='setglobal sh=/bin/foo | setlocal sh=/bin/bar'
 for command in commands:
  restore=setup+' | '+command+' '+name+'<'
  cases += [restore,restore+' | setlocal '+name+'? | setglobal '+name+'?']
for command in commands:
 cases += [command+' '+prefix+'nu<' for prefix in ['no','inv']]
 cases += [command+' '+word for word in ['nosw<','invsh<','sw<bad','nu<bad']]
assert len(cases)==len(set(cases))==72
output=Path(os.environ.get('RV_OPTION_RESTORE_OBSERVATIONS','target/option-restore.json'));output.parent.mkdir(parents=True,exist_ok=True);rows=[]
with tempfile.TemporaryDirectory(prefix='rv-option-restore-') as directory:
 root=Path(directory)
 try:
  for index,command in enumerate(cases):
   script=['let failed=0','let exception=""','redir => captured','try','silent execute '+json.dumps(command),'catch','let failed=1','let exception=v:exception',"echo matchstr(v:exception, 'E[0-9]\\+:.*')",'endtry','redir END']
   values=[]
   for name in names:
    pair=[]
    for scope in ['l','g']:
     option='&'+scope+':'+name
     pair.append("map(range(strlen("+option+")), 'char2nr(strpart("+option+",v:val,1))')" if name=='sh' else option)
    values.append('['+','.join(pair)+']')
   script += ['call writefile([json_encode([['+','.join(values)+'],failed,exception,captured])],"native.json")','qa!'];source='\n'.join(script)+'\n';(root/'commands.vim').write_text(source)
   native_run=subprocess.run(['vim','-Nu','NONE','-N','-n','-i','NONE','--not-a-term','-S','commands.vim'],cwd=root,capture_output=True,timeout=10);assert native_run.returncode==0,(index,native_run.stderr)
   raw=(root/'native.json').read_bytes();values,failed,exception,captured=json.loads(raw);native=[values,bool(failed),list(captured.strip('\n').encode()) or None]
   run=subprocess.run(['target/debug/examples/shell-option-driver',command,'option-restore','--full-message'],capture_output=True,text=True,timeout=10);assert run.returncode==0,(index,run.stderr)
   rust=json.loads(run.stdout);rows.append({'case':index,'command':command,'source':source,'native_raw':list(raw),'native_exception':exception,'native':native,'rust':rust,'native_exit':native_run.returncode,'rust_exit':run.returncode,'differences':[] if native==rust else ['state']});print(index,rows[-1]['differences'],flush=True)
 finally:output.write_text(json.dumps(rows))
assert len(rows)==72 and not any(row['differences'] for row in rows),[(row['case'],row['command'],row['native'],row['rust']) for row in rows if row['differences']]
print('Option restore: 72 complete local/global value and query/diagnostic byte states matched Vim 8.2',flush=True)
