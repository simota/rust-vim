#!/usr/bin/env python3
"""範囲filterの全状態・mark・単一undoをNativeへ照合する。"""
import json,os,subprocess,tempfile
from pathlib import Path
from mapping_reference import native_state
initial='  aaa\nbbb\nccc\nddd';prefix='majmbjmcjmd"zyygg';observations=[];failures=[]
output=Path(os.environ.get('RV_FILTER_STATE_OBSERVATIONS','/tmp/rust-vim-filter-pipe-states.json'))
commands=['2,3!cat','2,3!head -n 1','2,3!printf new','2,3!true','%!cat','%!true',r"1!printf '  X\nY\nZ\n'"]
commands += ['g/^/.!cat','g/^/.!true',r"g/^/.!printf 'X\nY\n'"]
for stmp in [True,False]:
 for command in commands:
  for tail in ['', 'u','u\x12']:
   with tempfile.TemporaryDirectory(prefix='rust-vim-filter-state-') as directory:
    root=Path(directory);keys=prefix+':'+command+'\r'+tail
    native=native_state(initial,'set '+('stmp' if stmp else 'nostmp'),keys,root,time_steps={0:1000},filter_barriers={len(prefix+':'+command+'\r'):4 if command.startswith('g/') else 1});native_tree=native.pop('history');source=root/'vim-input';native_file=list(source.read_bytes())
    program={'commands':['set '+('stmp' if stmp else 'nostmp')],'keys':keys+'\x1b','physical_keys':True,'setup_as_keys':True,'key_delay_ms':10,'time_steps':{0:1000}};(root/'program.json').write_text(json.dumps(program))
    result=subprocess.run(['target/debug/examples/ex-driver',str(source),str(root/'program.json'),'--commands'],capture_output=True,text=True,timeout=10)
    assert result.returncode==0,(command,tail,result.stderr)
    rust=json.loads(result.stdout);rust_history=rust.pop('history');native_history={key:native_tree[key] for key in ['seq_cur','seq_last','save_cur','save_last','time_cur']}
    item={'shelltemp':stmp,'initial':initial,'command':command,'tail':tail,'keys':keys,'native':native,'rust':rust,'native_observer':json.loads((root/'observer-exit.json').read_text()),'native_undo_tree':native_tree,'native_history':native_history,'rust_history':rust_history,'native_file':native_file,'rust_file':list(source.read_bytes())};observations.append(item)
    if native!=rust or native_history!=rust_history or item['native_file']!=item['rust_file']:failures.append(item)
    output.write_text(json.dumps({'observed':len(observations),'observations':observations,'failures':failures},ensure_ascii=False,indent=2))
    print('filter',command,repr(tail),'failures',len(failures),flush=True)
assert not failures,len(failures)
print('Filter: complete states/history/original bytes matched',len(observations))
