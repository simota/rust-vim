#!/usr/bin/env python3
"""設定済み入力termcodeの照会をNativeの表示/成否/格納byteへ比較する。"""
import json,os,re,subprocess,tempfile
from pathlib import Path

assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
output=Path(os.environ.get('RV_TERMCODE_QUERY_OBSERVATIONS','target/termcode-query.json'))
names=[('t_zz',[122,122]),('<Up>',[107,117]),('<M-x>',[242,248]),('<C-X>',[242,24]),
       ('<Char-65>',[242,65]),('<Tab>',[242,9]),('<NL>',[242,10]),('<Esc>',[242,27]),
       ('<Space>',[242,32]),('<Bar>',[242,124]),('<Bslash>',[242,92]),('<lt>',[242,60]),
       ('<C-Space>',[255,88]),('<M-Char-127>',[242,255]),
       ('<Nul>',[255,88]),('<C-@>',[255,88]),('<Char-0>',[255,88])]
# Select raw ASCII ids, then let the Native oracle supply their canonical labels.
pairs=re.findall(r'\[(\d+), (\d+)\] =>',Path('crates/rv-ex/src/options/terminal_codes/names.rs').read_text())
raw=[(int(a),int(b)) for a,b in pairs if all(33<=int(x)<=126 and chr(int(x)) not in '|"\\' for x in [a,b])]
assert len(pairs)==125
names += [('<t_'+chr(a)+chr(b)+'>',[a,b]) for a,b in raw]
assert len(names)==89
cases=[]
for name,pair in names:
 for value in ['ABC','\x1bOA','日本語$HOME',r'a\ b','\x7f','\u200b']:
  for suffix in ['', '?']:
   cases.append({'commands':['set '+name+'='+value,'set '+name+suffix],'names':[pair]})
for name,pair in names[:17]:
 for query in [name+'?',name+'??',name+'?junk']:
  cases.append({'commands':['set '+name+'=ABC','set '+query],'names':[pair]})
cases += [{'commands':['set t_zz=','set t_zz?'],'names':[[122,122]]},
          {'commands':['set t_zz?'],'names':[[122,122]]},
          {'commands':['set t_zz=ABC <Up>=\x1bOA','set nu? t_zz? <Up>? sw?'],'names':[[122,122],[107,117]]}]
assert len(cases)==1122
cases += [
 {'commands': [f'{scope} {name} \t=ABC', f'{scope} {name} {operator}'], 'names': [pair]}
 for scope in ('set', 'setlocal', 'setglobal')
 for name, pair in names[:3]
 for operator in ('?', '!')
]
assert len(cases)==1140
observations=[]
for index,case in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-termcode-query-') as directory:
  root=Path(directory)
  body=['set encoding=utf-8','call setline(1,"abc")','let reports=[]']
  for command in case['commands']:
   body += ['let failed=0','redir => captured','try','silent execute '+json.dumps(command,ensure_ascii=False),'catch','let failed=1','endtry','redir END',
            'let captured=trim(captured,"\\n")',"call add(reports,{'failed':failed != 0,'message':failed || empty(captured) ? v:null : captured})"]
  body += ["let result={'reports':reports,'values':[],'text':join(getline(1,'$'),\"\\n\"),'cursor':getpos('.')[1:2]}"]
  for pair in case['names']:
   name='&t_'+''.join('\\x%02x'%b for b in pair)
   body += ['let value=""','try','let value=getbufvar(bufnr("%"),"'+name+'")','catch','endtry',"call add(result.values,map(range(strlen(value)), 'char2nr(strpart(value,v:val,1),1)'))"]
  body += ['call writefile([json_encode(result)],"state")','qa!']
  (root/'commands.vim').write_text('\n'.join(body)+'\n')
  proc=subprocess.run(['vim','-Nu','NONE','-N','-n','-i','NONE','-es','-S','commands.vim'],cwd=root,capture_output=True,timeout=10)
  assert proc.returncode==0,(index,proc.stderr)
  native=json.loads((root/'state').read_text())
  rust=json.loads(subprocess.check_output(['target/debug/examples/terminal-settings-driver'],input=json.dumps({**case,'reports':True}),text=True,timeout=10))
  item={'case':index,'input':case,'native':native,'rust':rust};observations.append(item)
  output.write_text(json.dumps({'observed':len(observations),'expected_cases':len(cases),'observations':observations},ensure_ascii=False))
  assert native==rust,item
  if index%100==0:print('termcode query',index,len(cases),'matched',flush=True)
print('Termcode queries:',len(cases),'reports/bytes/text/cursor matched')
