#!/usr/bin/env python3
"""番号指定のundoを本文・cursor・43register・71mark・元file bytesで比較する。"""
import json,os,shutil,subprocess,tempfile
from pathlib import Path
from mapping_reference import native_state
assert subprocess.check_output([shutil.which('vim'),'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[]
for initial in ['abcdef\nnext', '一二三四五六\n次の行', 'abc\n\ndef', '']:
 for prelude in ['xxx', 'xj0xk0x', 'xxuiZ\x1b', 'xxuuiY\x1b', 'xxx3u', 'xxxu', '']:
  for command in [':undo 0\r', ':undo 1\r', ':undo 2\r', ':undo 3\r', ':undo 9\r', ':undo 0|undo 2\r', ':undo 2\ru\x12', ':undo 1|normal! x\r']:
   cases.append({'initial':initial,'keys':prelude+command})
for prelude in ['xx:w\r:e!\r', 'xx:w\rx:e!\r', 'xx:w\r:e!\rx']:
 for command in [':undo 0\r', ':undo 1\r', ':undo 2\r', ':undo 3\r', ':undo 9\r', ':undo 0|undo 2\r', ':undo 2\ru\x12', ':undo 1|normal! x\r']:
  cases.append({'initial':'abcdef\nnext','keys':prelude+command})
assert len(cases)==248
out=[];failures=[];output=Path(os.environ.get('RV_HISTORY_OBSERVATIONS','/tmp/rust-vim-absolute-history-differential.json'))
for index,case in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-history-diff-') as directory:
  root=Path(directory);native=native_state(case['initial'],'',case['keys'],root,expected_exit=0,time_steps={})
  native['history']={key:native['history'][key] for key in ['seq_cur','seq_last','save_cur','save_last']}
  source=root/'vim-input';native_file=list(source.read_bytes());source.write_text(case['initial']+('\n' if case['initial'] else ''))
  program={'commands':[],'keys':case['keys']+'\x1b','physical_keys':True,'setup_as_keys':True,'key_delay_ms':10,'time_steps':{}};(root/'program.json').write_text(json.dumps(program))
  result=subprocess.run(['target/debug/examples/ex-driver',str(source),str(root/'program.json'),'--commands'],capture_output=True,text=True,timeout=10)
  assert result.returncode==0,(index,result.stderr)
  rust=json.loads(result.stdout);rust['history']={key:rust['history'][key] for key in native['history']};item={'case':index,'input':case,'native':native,'rust':rust,'native_file':native_file,'rust_file':list(source.read_bytes()),'observer_exit':json.loads((root/'observer-exit.json').read_text())};out.append(item)
  if native!=rust or item['native_file']!=item['rust_file']:failures.append(item)
  output.write_text(json.dumps({'observed':len(out),'observations':out,'failures':failures},ensure_ascii=False))
  if index%20==0:print('history',index,len(cases),'failures',len(failures),flush=True)
assert len(out)==len(cases)==248
assert not failures,[item['case'] for item in failures]
print('Ex absolute history:',len(out),'complete states and file bytes matched')
