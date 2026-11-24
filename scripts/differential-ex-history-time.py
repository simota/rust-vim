#!/usr/bin/env python3
"""本文/cursor/43register/71mark/元fileと履歴の5値を比較し、Native全undotreeも保持する。"""
import json,os,shutil,subprocess,tempfile
from pathlib import Path
from mapping_reference import native_state
assert subprocess.check_output([shutil.which('vim'),'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
original=[{'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 1s\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'cdef\nnext',
  'predicted_time_cur': 1020},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 10s\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'bcdef\nnext',
  'predicted_time_cur': 1010},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 11s\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'bcdef\nnext',
  'predicted_time_cur': 1010},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 20s\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'abcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 21s\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'abcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 0s\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'def\nnext',
  'predicted_time_cur': 1021},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 20s\r:later 10s\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'cdef\nnext',
  'predicted_time_cur': 1010},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 1m\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'abcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 1h\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'abcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 1d\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'abcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 1s\r',
  'time_steps': {0: 1000},
  'predicted_native_text': 'abcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 1s\r:later 1s\r',
  'time_steps': {0: 1000},
  'predicted_native_text': 'def\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 9223372036854775807m\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'def\nnext',
  'predicted_time_cur': 1021},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 9223372036854775807h\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'def\nnext',
  'predicted_time_cur': 1021},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 9223372036854775807d\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'def\nnext',
  'predicted_time_cur': 1021},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:later 9223372036854775807m\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'abcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 9223372036854775807s\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'abcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:later 9223372036854775807s\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'def\nnext',
  'predicted_time_cur': 1021},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 1d\r:later 9223372036854775807s\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'bcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 1d\r:later 9223372036854775807m\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020},
  'predicted_native_text': 'abcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'xxx:earlier 20s\r:later 10s\r',
  'time_steps': {0: 1000, 1: 1010, 2: 1020, 16: 1009},
  'predicted_native_text': 'bcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'xu:later 1s\r',
  'time_steps': {0: 1010, 2: 1009},
  'predicted_native_text': 'abcdef\nnext',
  'predicted_time_cur': 1010}]
assert len(original)==22
cases=list(original)
commands=[':earlier 1s\r',':earlier 0s\r',':earlier 10s\r',':earlier 1m\r',':earlier 1h\r',':earlier 1d\r',':earlier 1s\r:later 1s\r',':earlier 1d\r:later 1m\r',':earlier 1d\r:later 1h\r',':later 0s\r',':later 20s\r',':earlier 2s\r:earlier 1\r']
for initial in ['abcdef\nnext','一二三四五六\n次の行','abc\n\ndef','']:
 for clock in [[1000,1010,1020],[1000,1000,1000],[1020,1010,1000],[1000,1060,4600]]:
  for command in commands:
   cases.append({'initial':initial,'keys':'xxx'+command,'time_steps':dict(enumerate(clock))})
for prelude,indices in [('xxuiZ\x1b',[0,1,3]),('xxuiZ\x1bu',[0,1,3]),('xxuiZ\x1bx',[0,1,3,6]),('xuiY\x1bu',[0,2])]:
 for clock in [[1000+10*i for i in range(len(indices))],[1000]*len(indices),[1030-10*i for i in range(len(indices))]]:
  for command in commands:
   cases.append({'initial':'abcdef\nnext','keys':prelude+command,'time_steps':dict(zip(indices,clock))})
for name in ['earlier','later']:
 for argument in ['s','1S','1 s','1.5s','-1s','+1s','1ms','1sm']:
  cases.append({'initial':'abcdef\nnext','keys':'xxx:'+name+' '+argument+'\r','time_steps':{0:1000,1:1010,2:1020}})
 for argument in ['s','1S','1 s','1sm']:
  cases.append({'initial':'abcdef\nnext','keys':'xxx:'+name+' '+argument+'|d\r','time_steps':{0:1000,1:1010,2:1020}})
for command in [':1earlier 1s\r',':1later 1s\r',':earlier! 1s\r',':later! 1s\r']:
 cases.append({'initial':'abcdef\nnext','keys':'xxx'+command,'time_steps':{0:1000,1:1010,2:1020}})
for setup in [':nmap Q iA<Esc>liB<Esc>\r',':nmap Q xx\r',':nmap Q iA<Esc>:w<CR>iB<Esc>\r']:
 for suffix in ['',':earlier 1s\r',':earlier 0s\r',':earlier 1s\r:later 1s\r']:
  cases.append({'initial':'abcdef\nnext','keys':setup+'Q'+suffix,'time_steps':{len(setup):1000}})
assert len(cases)==398
position_contracts=[{'initial': 'abcdef\nnext',
  'keys': 'xxuiZ\x1buiY\x1b:earlier 10s\r',
  'time_steps': {0: 1000, 1: 1010, 3: 1020, 7: 1030},
  'predicted_native_text': 'bcdef\nnext',
  'predicted_time_cur': 1030},
 {'initial': 'abcdef\nnext',
  'keys': 'xxuiZ\x1buiY\x1b:earlier 10s\r\x12',
  'time_steps': {0: 1000, 1: 1010, 3: 1020, 7: 1030},
  'predicted_native_text': 'Zbcdef\nnext',
  'predicted_time_cur': 1020},
 {'initial': 'abcdef\nnext',
  'keys': 'xxuiZ\x1buiY\x1b:earlier 10s\r:later 1\r',
  'time_steps': {0: 1000, 1: 1010, 3: 1020, 7: 1030},
  'predicted_native_text': 'Zbcdef\nnext',
  'predicted_time_cur': 1020},
 {'initial': 'abcdef\nnext',
  'keys': 'xxuiZ\x1buiY\x1b:earlier 10s\r:earlier 1\r',
  'time_steps': {0: 1000, 1: 1010, 3: 1020, 7: 1030},
  'predicted_native_text': 'bcdef\nnext',
  'predicted_time_cur': 1030},
 {'initial': 'abcdef\nnext',
  'keys': 'xxuiZ\x1buiY\x1b:earlier 10s\r:w\r',
  'time_steps': {0: 1000, 1: 1010, 3: 1020, 7: 1030},
  'predicted_native_text': 'bcdef\nnext',
  'predicted_time_cur': 1030},
 {'initial': 'abcdef\nnext',
  'keys': 'xxuiZ\x1buiY\x1b:earlier 10s\r:w\r:earlier 1f\r',
  'time_steps': {0: 1000, 1: 1010, 3: 1020, 7: 1030},
  'predicted_native_text': 'abcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'xxuiZ\x1buiY\x1b:earlier 10s\r:w\r\x12',
  'time_steps': {0: 1000, 1: 1010, 3: 1020, 7: 1030},
  'predicted_native_text': 'Zbcdef\nnext',
  'predicted_time_cur': 1020},
 {'initial': 'abcdef\nnext',
  'keys': 'xxuiZ\x1buiY\x1b:earlier 10s\r:later 0\r',
  'time_steps': {0: 1000, 1: 1010, 3: 1020, 7: 1030},
  'predicted_native_text': 'cdef\nnext',
  'predicted_time_cur': 1010},
 {'initial': 'abcdef\nnext',
  'keys': 'xxuiZ\x1buiY\x1b:earlier 10s\r:earlier 0\r',
  'time_steps': {0: 1000, 1: 1010, 3: 1020, 7: 1030},
  'predicted_native_text': 'cdef\nnext',
  'predicted_time_cur': 1010},
 {'initial': 'abcdef\nnext',
  'keys': 'xxuiZ\x1buiY\x1b:earlier 10s\r:earlier 2\r',
  'time_steps': {0: 1000, 1: 1010, 3: 1020, 7: 1030},
  'predicted_native_text': 'abcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'x:w\rxuiZ\x1b:w\r:w\ru:w\riY\x1b:w\r:earlier 3f\r',
  'time_steps': {0: 1000},
  'predicted_native_text': 'bcdef\nnext',
  'predicted_time_cur': 1000},
 {'initial': 'abcdef\nnext',
  'keys': 'x:w\rxuiZ\x1b:w\r:w\ru:w\riY\x1b:w\r:earlier 3f\r\x12',
  'time_steps': {0: 1000},
  'predicted_native_text': 'Zbcdef\nnext',
  'predicted_time_cur': 1000}]
cases.extend(position_contracts)
assert len(cases)==410
out=[];failures=[];output=Path(os.environ.get('RV_HISTORY_TIME_OBSERVATIONS','/tmp/rust-vim-ex-history-time-differential.json'))
for index,case in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-history-time-diff-') as directory:
  root=Path(directory)
  native=native_state(case['initial'],'',case['keys'],root,expected_exit=0,
                      time_steps=case['time_steps'],finish_normal_observation=True)
  native_tree=native.pop('history');source=root/'vim-input';native_file=list(source.read_bytes());source.write_text(case['initial']+('\n' if case['initial'] else ''))
  program={'commands':[],'keys':case['keys']+'\x1b','physical_keys':True,'setup_as_keys':True,'key_delay_ms':10,'time_steps':case['time_steps']};(root/'program.json').write_text(json.dumps(program))
  result=subprocess.run(['target/debug/examples/ex-driver',str(source),str(root/'program.json'),'--commands'],capture_output=True,text=True,timeout=10)
  assert result.returncode==0,(index,result.stderr)
  rust=json.loads(result.stdout);rust_history=rust.pop('history');native_history={name:native_tree[name] for name in ['seq_cur','seq_last','save_cur','save_last','time_cur']}
  item={'case':index,'input':case,'native':native,'rust':rust,'native_history':native_history,'rust_history':rust_history,'native_undo_tree':native_tree,'native_file':native_file,'rust_file':list(source.read_bytes()),'observer_exit':json.loads((root/'observer-exit.json').read_text())};out.append(item)
  if native!=rust or native_history!=rust_history or item['native_file']!=item['rust_file'] or ('predicted_native_text' in case and (native['text']!=case['predicted_native_text'] or native_tree['time_cur']!=case['predicted_time_cur'])):failures.append(item)
  output.write_text(json.dumps({'observed':len(out),'observations':out,'failures':failures},ensure_ascii=False))
  if index%20==0:print('history time',index,len(cases),'failures',len(failures),flush=True)
assert len(out)==len(cases)==410
assert not failures,[item['case'] for item in failures]
print('Ex timed history:',len(out),'states, history metadata and file bytes matched')
