#!/usr/bin/env python3
"""通常の:!完了後の全状態と外部副作用をVim 8.2へ照合する。"""
import json,os,subprocess,tempfile
from pathlib import Path
from mapping_reference import native_state

driver=str(Path('target/debug/examples/ex-driver').resolve())
output=Path(os.environ.get('RV_SHELL_STATES','/tmp/rust-vim-shell-states.json'))
observations=[]
cases=[['true'],['false'],['exit 7'],['printf abc > shell-output'],['printf abc | tr a-z A-Z > shell-output'],[r'printf "a b" > shell-output'],['printf first > shell-output','!'],[r'printf \! > shell-output'],['printf one > shell-output','printf two >> shell-output'],['printf three > shell-output','printf ! >> shell-output']]
cases += [['exit '+str(code)] for code in [0,1,122,126,127,255]]
cases += [['kill -TERM $$']]
cases += [[command] for command in ['echo %:t > shell-output','echo %:p > shell-output','echo %:p:h > shell-output','echo %:t:r > shell-output','echo %:S > shell-output','echo <cfile> > shell-output','echo <cword>:S > shell-output']]
cases += [['echo % > shell-output','!']]
with tempfile.TemporaryDirectory(prefix='rust-vim-shell-state-') as directory:
    root=Path(directory);previous=Path.cwd()
    try:
        os.chdir(root)
        for commands in cases:
            keys=''.join(':!'+command+'\r\r' for command in commands)+'lx'
            native=native_state('abcdef\nsecond','set shell=/bin/sh',keys,root)
            path=root/'shell-output';native_file=list(path.read_bytes()) if path.exists() else None
            if path.exists():path.unlink()
            program={'commands':['set shell=/bin/sh'],'setup_as_keys':True,'keys':''.join(':!'+command+'\r' for command in commands)+'lx','physical_keys':True,'key_delay_ms':10}
            (root/'program.json').write_text(json.dumps(program))
            actual=json.loads(subprocess.check_output([driver,str(root/'vim-input'),str(root/'program.json'),'--commands'],timeout=10))
            actual_file=list(path.read_bytes()) if path.exists() else None
            if path.exists():path.unlink()
            item={'commands':commands,'native':native,'rust':actual,'native_file':native_file,'rust_file':actual_file};observations.append(item);output.write_text(json.dumps(observations))
            assert native==actual and native_file==actual_file,item
            print('shell full state',commands,'matched',flush=True)
    finally:os.chdir(previous)
