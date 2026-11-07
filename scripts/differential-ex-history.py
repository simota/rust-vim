#!/usr/bin/env python3
"""数字指定のearlier/laterを本文・cursor・43register・71mark・元file bytesで比較する。"""
import json,os,shutil,subprocess,tempfile
from pathlib import Path
from mapping_reference import native_state
assert subprocess.check_output([shutil.which('vim'),'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
original=[
 'xx:earlier\r','xxx:earlier 2\r','xxx:earlier 0\r','xxx:earlier 20\r',
 'xxuiZ\x1b:earlier 1\r','xxuiZ\x1b:earlier 2\r','xxuu:later\r',
 'xxuu:later 2\r','xxuu:later 20\r','xx:earlier 1\r:later 0\r',
 'xxuiZ\x1b:earlier 1\r:later 1\r','xx:earlier -1\r','xx:earlier 2x\r',
 'xx:later +1\r','xx:earlier 01\r',
]
cases=[{'initial':'abcdef\nnext','keys':keys} for keys in original]
for initial in ['abcdef\nnext','一二三四五六\n次の行','abc\n\ndef','']:
 for prelude in ['xxx','xj0xk0x','iAB\x1blx','xxuiZ\x1b','xuiY\x1bu']:
  for command in [':earlier\r',':earlier 0\r',':earlier 1\r',':earlier 2\r',':earlier 20\r',':earlier 1\r:later\r',':earlier 20\r:later 2\r',':later 0\r',':later 2\r',':earlier 2\r:later 20\r',':earlier -1\r',':later 1.5\r']:
   cases.append({'initial':initial,'keys':prelude+command})
for name in ['earlier','later']:
 for argument in ['-1','+1','1.5','2 3','0x1',"1'0",'１２','1x']:
  cases.append({'initial':'abcdef\nnext','keys':'xxx:'+name+' '+argument+'\r'})
for command in [':earlier 1|d\r',':earlier 1x|d\r',':later 1|d\r',':earlier! 1\r',':later! 1\r',':1earlier 1\r',':1later 1\r',':ea 1\r',':lat 1\r']:
 cases.append({'initial':'abcdef\nnext','keys':'xx'+command})
out=[];failures=[];output=Path(os.environ.get('RV_HISTORY_OBSERVATIONS','/tmp/rust-vim-ex-history-differential.json'))
for index,case in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-history-diff-') as directory:
  root=Path(directory);native=native_state(case['initial'],'',case['keys'],root,expected_exit=0)
  source=root/'vim-input';native_file=list(source.read_bytes());source.write_text(case['initial']+('\n' if case['initial'] else ''))
  program={'commands':[],'keys':case['keys']+'\x1b','physical_keys':True,'setup_as_keys':True,'key_delay_ms':10};(root/'program.json').write_text(json.dumps(program))
  result=subprocess.run(['target/debug/examples/ex-driver',str(source),str(root/'program.json'),'--commands'],capture_output=True,text=True,timeout=10)
  assert result.returncode==0,(index,result.stderr)
  rust=json.loads(result.stdout);item={'case':index,'input':case,'native':native,'rust':rust,'native_file':native_file,'rust_file':list(source.read_bytes()),'observer_exit':json.loads((root/'observer-exit.json').read_text())};out.append(item)
  if native!=rust or item['native_file']!=item['rust_file']:failures.append(item)
  output.write_text(json.dumps({'observed':len(out),'observations':out,'failures':failures},ensure_ascii=False))
  if index%20==0:print('history',index,len(cases),'failures',len(failures),flush=True)
assert len(out)==len(cases)==280
assert not failures,[item['case'] for item in failures]
print('Ex numeric history:',len(out),'complete states and file bytes matched')
