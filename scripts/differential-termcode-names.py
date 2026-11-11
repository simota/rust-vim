#!/usr/bin/env python3
"""修飾キー名の受理・拒否、照会表示、コード値をNativeへ比較する。"""
import json,os,re,subprocess,tempfile
from pathlib import Path

assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
output=Path(os.environ.get('RV_TERMCODE_NAME_OBSERVATIONS','target/termcode-names.json'))
# Names and modifiers are inputs; Native supplies acceptance, values and display.
source=Path('crates/rv-ex/src/options/terminal_codes/names.rs').read_text()
canonical=re.findall(r'\[\d+, \d+\] => "([^"]+)"',source)
assert len(canonical)==125
aliases=['BackSpace','Delete','Ins','NewLine','LineFeed','LF','Return','Enter','MouseDown','MouseUp','CSI','Tab']
pairs=[list(map(int,p)) for p in re.findall(r'\[(\d+), (\d+)\] =>',source)]
modifier_source=Path('crates/rv-ex/src/options/terminal_codes/modifiers.rs').read_text()
pairs += [list(map(int,p)) for p in re.findall(r'\[(\d+), (\d+)\]',modifier_source)]
pairs += [[242,n] for n in range(256)] + [[255,255],[0,128],[0,0],[1,0]]
pairs=list(map(list,dict.fromkeys(map(tuple,pairs))))
cases=[]
for name in canonical+aliases:
 for prefix in ['', 'S-', 'C-', 'M-', 'C-S-', 'S-C-', 'S-S-', 'T-']:
  key='<'+prefix+name+'>'
  cases.append({'commands':['set '+key+'=ABC','set '+key+'?'],'names':pairs})
for name in ['a','A','z','1','2','6','-','@','?','[','_','>','é','あ','Char-65','Char-0','Char-0o101','Char-08','Char-0129','Char-0b1000001','Char--1','Char-2147483647','Char-2147483648','Char-4294967295','Char-4294967296','Char-18446744073709551615','Char-18446744073709551616']:
 for prefix in ['', 'S-', 'C-', 'SC-', 'M-', 'M-C-', 'C-M-', 'S-A-', 'T-', '2-']:
  key='<'+prefix+name+'>'
  cases.append({'commands':['set '+key+'=ABC','set '+key+'?'],'names':pairs})
assert len(cases)==1366
for name in ['*S-Home','*C-a','*Up','*Char-65','*C-S-Home','*M->']:
 cases.append({'commands':['set <'+name+'>=ABC','set <'+name+'>?'],'names':pairs})
assert len(cases)==1372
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
   # getbufvar's t_xx parser cannot address a NUL byte. The numeric-name
   # query can; these fixtures only assign printable ASCII ABC, so the
   # display after Native's 17-byte label is also the complete value.
   if 0 in pair:
    number=2147483648 if pair==[0,0] else 2**32-(pair[0]+pair[1]*256)
    body += ['let value=""','try','let value=strpart(trim(execute("set <Char-'+str(number)+'>?"),"\\n"),17)','catch','endtry',"call assert_true(value == '' || value == 'ABC')", "call add(result.values,map(range(strlen(value)), 'char2nr(strpart(value,v:val,1),1)'))"]
    continue
   name='&t_'+''.join('\\x%02x'%b for b in pair)
   body += ['let value=""','try','let value=getbufvar(bufnr("%"),"'+name+'")','catch','endtry',"call add(result.values,map(range(strlen(value)), 'char2nr(strpart(value,v:val,1),1)'))"]
  body += ['if !empty(v:errors) | cquit | endif','call writefile([json_encode(result)],"state")','qa!']
  (root/'commands.vim').write_text('\n'.join(body)+'\n')
  proc=subprocess.run(['vim','-Nu','NONE','-N','-n','-i','NONE','-es','-S','commands.vim'],cwd=root,capture_output=True,timeout=10)
  assert proc.returncode==0,(index,proc.stderr)
  native=json.loads((root/'state').read_text())
  rust=json.loads(subprocess.check_output(['target/debug/examples/terminal-settings-driver'],input=json.dumps({**case,'reports':True}),text=True,timeout=10))
  item={'case':index,'input':case,'native':native,'rust':rust};observations.append(item)
  output.write_text(json.dumps({'observed':len(observations),'expected_cases':len(cases),'observations':observations},ensure_ascii=False))
  assert native==rust,item
  if index%100==0:print('termcode names',index,len(cases),'matched',flush=True)
print('Termcode names:',len(cases),'reports/bytes/text/cursor matched')
