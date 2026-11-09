#!/usr/bin/env python3
"""Normal J/gJを本文・cursor・43register・71mark・元file bytesで比較する。"""
import json,os,shutil,subprocess,tempfile
from pathlib import Path
from mapping_reference import native_state
assert subprocess.check_output([shutil.which('vim'),'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[]
for initial in ['abc\n  def\nlast', 'word.\nnext\n!\nend', 'a \n\nb', 'a\t\n  b',
                '日\n本\n語', 'a\n)end\nz', '', 'a']:
 for command in ['J', '1J', '3J', '9J', 'gJ', '3gJ', 'Ju', 'Ju\x12']:
  cases.append({'initial':initial, 'keys':command})
for initial in ['abc\ndef\nlast', 'a\n']:
 for command in ['GJ', 'G9J', 'J.', 'jJ']:
  cases.append({'initial':initial, 'keys':command})
for option in ['nojoinspaces', 'joinspaces']:
 for initial in ['a.\nb', 'a. \nb', 'a\t\n b', 'a?\n) x\nlast']:
  cases.append({'initial':initial, 'keys':':set '+option+'\rJ'})
assert len(cases)==80
for initial in ['aa\nbb\ncc\ndd\nee', 'aa\nbb\ncc\ndd\nee\nff']:
 for command in ['3j9Jgg.', '3j9gJgg.']:
  cases.append({'initial':initial, 'keys':command})
assert len(cases)==84
out=[];failures=[];output=Path(os.environ.get('RV_NORMAL_JOIN_OBSERVATIONS','/tmp/rust-vim-normal-join-differential.json'))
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
assert len(out)==len(cases)==84
assert not failures,[item['case'] for item in failures]
print('Normal joins:',len(out),'complete states and file bytes matched')
