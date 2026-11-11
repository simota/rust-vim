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
assert len(cases)==280
file_contracts=[
 'x:w\rx:earlier 1f\r','x:w\rx:w\r:earlier 1f\r','x:w\rx:w\r:earlier 2f\r',
 'xx:earlier 1f\r','x:w\rxx:earlier 1f\r:later 1f\r','x:w\rx:w\rxx:earlier 2f\r',
 'xx:earlier 0f\r','x:w\rx:earlier 0f\r','x:w\rx:later 0f\r',
 'x:w\r:w\rx:earlier 1f\r','x:w\r:w\rx:earlier 2f\r','x:w\r:w\rx:earlier 1f\r:later 1f\r',
]
cases.extend({'initial':'abcdef\nnext','keys':keys} for keys in file_contracts)
for initial in ['abcdef\nnext','一二三四五六\n次の行','abc\n\ndef','']:
 for prelude in ['x:w\rx','x:w\rx:w\rx','x:w\r:w\rx','x:w\rxuiZ\x1b:w\rx']:
  for command in [':earlier 0f\r',':earlier 1f\r',':earlier 2f\r',':earlier 20f\r',':later 0f\r',':later 1f\r',':earlier 2f\r:later 1f\r',':earlier 20f\r:later 20f\r']:
   cases.append({'initial':initial,'keys':prelude+command})
for name in ['earlier','later']:
 for argument in ['f','-1f','1ff','1 f','1F','f1','1fx','+1f']:
  cases.append({'initial':'abcdef\nnext','keys':'x:w\rx:'+name+' '+argument+'\r'})
for suffix in ['Q','Qu','Q:earlier 1f\r']:
 cases.append({'initial':'abcdef\nnext','keys':':nmap Q iA<Esc>:w<CR>iB<Esc>\r'+suffix})
for suffix in [':earlier 1f\r',':earlier 2f\r',':earlier 1f\r:later 1f\r',':earlier 1f|d\r']:
 cases.append({'initial':'abcdef\nnext','keys':'x:w\rx:w\ruiZ\x1b:w\r'+suffix})
assert len(cases)==443
linear='x:w\rx:w\r:w\rx:w\r'
gaps=[linear+':earlier 2f\r',linear+':earlier 4f\r:later 2f\r',linear+':earlier 3f\r',linear+':earlier 1f\r',':w\rx:earlier 1f\r',':w\rx:earlier 2f\r',':w\rx:earlier 0f\r',':w\rx:later 0f\r']
cases.extend({'initial':'abcdef\nnext','keys':keys} for keys in gaps)
virtual='x:w\rxuiZ\x1b:w\r:w\ru:w\r\x12:earlier 1f\r'
cases.extend({'initial':'abcdef\nnext','keys':virtual+suffix} for suffix in ['',':earlier 1\r',':later 1\r'])
branch='x:w\rx:w\ruiZ\x1b:w\r:w\rx:w\r'
for prelude in [linear,branch,branch+':earlier 2\r',branch+':earlier 2\r:later 1\r']:
 for suffix in [':earlier 1f\r',':earlier 2f\r',':earlier 3f\r',':earlier 20f\r',':earlier 20f\r:later 1f\r',':earlier 20f\r:later 2f\r',':earlier 20f\r:later 3f\r',':earlier 2f\r:later 2f\r']:
  cases.append({'initial':'abcdef\nnext','keys':prelude+suffix})
assert len(cases)==486
for keys in ['xxxx:earlier 3\r:later 9223372036854775807\r',':w\rxxuu:later 9223372036854775807f\r','x:w\rx:w\rxx:earlier 2f\r:later 9223372036854775807f\r','xxxx:earlier 3\r:later 999999999999999999999999999999\r']:
 cases.append({'initial':'abcdef\nnext','keys':keys})
assert len(cases)==490
out=[];failures=[];output=Path(os.environ.get('RV_HISTORY_OBSERVATIONS','/tmp/rust-vim-ex-history-differential.json'))
for index,case in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-history-diff-') as directory:
  root=Path(directory);native=native_state(case['initial'],'',case['keys'],root,expected_exit=0,finish_normal_observation=True)
  source=root/'vim-input';native_file=list(source.read_bytes());source.write_text(case['initial']+('\n' if case['initial'] else ''))
  program={'commands':[],'keys':case['keys']+'\x1b','physical_keys':True,'setup_as_keys':True,'key_delay_ms':10};(root/'program.json').write_text(json.dumps(program))
  result=subprocess.run(['target/debug/examples/ex-driver',str(source),str(root/'program.json'),'--commands'],capture_output=True,text=True,timeout=10)
  assert result.returncode==0,(index,result.stderr)
  rust=json.loads(result.stdout);item={'case':index,'input':case,'native':native,'rust':rust,'native_file':native_file,'rust_file':list(source.read_bytes()),'observer_exit':json.loads((root/'observer-exit.json').read_text())};out.append(item)
  if native!=rust or item['native_file']!=item['rust_file']:failures.append(item)
  output.write_text(json.dumps({'observed':len(out),'observations':out,'failures':failures},ensure_ascii=False))
  if index%20==0:print('history',index,len(cases),'failures',len(failures),flush=True)
assert len(out)==len(cases)==490
assert not failures,[item['case'] for item in failures]
print('Ex numeric/file history:',len(out),'complete states and file bytes matched')
