#!/usr/bin/env python3
"""undolist待ちの入力と継続を本文/全register/全mark/履歴5値/保存byteで比較する。"""
import json,os,shutil,subprocess,tempfile
from pathlib import Path
from mapping_reference import native_state
assert subprocess.check_output([shutil.which('vim'),'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[]
original=['iA\x1b:nmap x l\r:undolist\rx', 'iA\x1b:nmap x l\r:nmap Q :undolist<CR>x\rQ', 'iA\x1b:nmap <CR> x\r:undolist\r\r']
for keys in original:
 cases.append({'initial':'abcdef\nnext','keys':keys,'time_steps':{0:1000}})
preludes=['','x','xx','xxx','xxu','xxuu','xxuiZ\x1b','x:w\r','xx:w\rx','iA\x1b:nmap x l\r']
tails=['\r','\rj','\rx','x','l','h','0','$',':d\r',':earlier\r','/next\r','\r:undolist\r\r']
for prelude in preludes:
 for tail in tails:
  cases.append({'initial':'abcdef\nnext','keys':prelude+':undolist\r'+tail,'time_steps':{0:1000}})
for prelude in preludes:
 for command in ['undolist|d','undolist|undolist']:
  cases.append({'initial':'abcdef\nnext','keys':prelude+':'+command+'\r\r','time_steps':{0:1000}})
assert len(cases)==143
for prelude in ['', 'x', 'xxu', 'iA\x1b']:
 for command in ['g/^/undolist','g/^/undolist|d','g/^/undolist|undolist','undolist|undolist|undolist']:
  cases.append({'initial':'abcdef\nnext','keys':prelude+':'+command+'\r\r','time_steps':{0:1000}})
assert len(cases)==159
for keys in ['iA\x1bqa:undolist\rxq','iA\x1bqa:undolist\r\rq','iA\x1b:nmap x l\rqa:undolist\rxq','iA\x1b:nmap x l\r:nnoremap Q :undolist<CR>x\rQ']:
 cases.append({'initial':'abcdef\nnext','keys':keys,'time_steps':{0:1000}})
assert len(cases)==163
cases.append({'initial':'abcdef\nnext','keys':'iA\x1b:nmap <BS> l\r:undolist\r\x7f','time_steps':{0:1000}})
assert len(cases)==164
normal_contexts=[('normal-bang-x', 'x', ':undolist|normal! x\r'), ('normal-x', 'x', ':undolist|normal x\r'), ('normal-map', 'x:nmap Q x\r', ':undolist|normal Q\r'), ('normal-bang-map', 'x:nmap Q x\r', ':undolist|normal! Q\r'), ('normal-macro', 'xqaxq', ':undolist|normal! @a\r'), ('normal-nested-list', 'x:nmap Q :undolist<CR>x\r', ':normal Q\r'), ('normal-count-q', 'x', ':undolist|normal! 2Q\r'), ('normal-operator-q', 'x', ':undolist|normal! dQ\r'), ('normal-replace-q', 'x', ':undolist|normal! rQ\r')]
for name,prelude,query in normal_contexts:
 cases.append({'initial':'abcdef\nnext','keys':prelude+query+'\r','time_steps':{0:1000}})
assert len(cases)==173
more_prelude='iA\x1bu'*30
for command in ['d','normal! x']:
 for tail in ['', 'q', ' \r']:
  predicted = ('next' if command=='d' else 'bcdef\nnext') if tail==' \r' else 'abcdef\nnext'
  cases.append({'initial':'abcdef\nnext','keys':more_prelude+':undolist|'+command+'\r'+tail,'time_steps':{0:1000},'predicted':predicted})
for command in ['undolist','undolist|d']:
 for response in ['q','\x1b']:
  cases.append({'initial':'abcdef\nnext','keys':':y\r'+more_prelude+':'+command+'\r'+response,'time_steps':{0:1000},'predicted':'abcdef\nnext'})
for command in ['d','normal! x']:
 for tail in ['\x03',':y\r']:
  cases.append({'initial':'abcdef\nnext','keys':more_prelude+':undolist|'+command+'\r'+tail,'time_steps':{0:1000}})
assert len(cases)==187
for tail in ['  \r','  \ru']:
 cases.append({'initial':'abcdef\nnext','keys':more_prelude+':g/^/d|undolist\r'+tail,'time_steps':{0:1000},'predicted':'abcdef\nnext' if tail.endswith('u') else ''})
assert len(cases)==189
for command,text in [('d','next'),('normal! x','bcdef\nnext')]:
 prefix=more_prelude+':undolist|'+command+'\r'
 cases.append({'initial':'abcdef\nnext','keys':prefix+' \r','time_steps':{0:1000,len(prefix):1100},'predicted_native_text':text,'predicted_time_cur':1101})
assert len(cases)==191


out=[];failures=[];output=Path(os.environ.get('RV_UNDOLIST_STATE_OBSERVATIONS','/tmp/rust-vim-undolist-state-differential.json'))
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
  if index%20==0:print('undolist states',index,len(cases),'failures',len(failures),flush=True)
assert len(out)==len(cases)==191
assert not failures,[item['case'] for item in failures]
print('Ex undolist:',len(out),'states, history metadata and file bytes matched')
