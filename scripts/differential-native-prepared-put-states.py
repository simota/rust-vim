#!/usr/bin/env python3
"""Native途中byteの編集をu32本文/全register/mark/履歴/実byteで比較する。"""
import json, os, subprocess, tempfile
from pathlib import Path
from mapping_reference import native_state
os.environ['SHELL']='/bin/sh'
cases=[(bytes([value]),register,command,suffix) for value in [0x80,0xbf,0xc0,0xdf,0xe0,0xf5,0xfd,0xff] for register in [b'\xc0\x80',b'\xcc\x81',b'\xc1\x80','日'.encode()] for command in ['$h"aP','$h"ap'] for suffix in ['', 'u','u\x12']]
rows=[];failures=[];output=Path('target/native-prepared-put-states-differential.json')
for index,(unit,register,command,suffix) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-native-utf8-state-') as directory:
        root=Path(directory);other=root/'other';saved=root/'saved';prepared=root/'prepared';prepared.write_bytes(register)
        source=b'A'+unit+'\u0301B\nX\n'.encode();other.write_bytes(source)
        load=':read !cat '+str(other)+'\r'
        keys=load+'G$ma2G0'+command+suffix+':write! '+str(saved)+'\r'
        row={'prepared':list(register),'case':index,'unit':list(unit),'command':command,'suffix':suffix};rows.append(row)
        try:
            native=native_state('seed','set nofixeol nofsync nobackup nowritebackup nostmp | call setreg("a",join(readfile("'+str(prepared)+'","b"),"\\n"),"v")',keys,root,time_steps={0:1},observed_options=['ff','fenc','eol','bomb'],native_codepoints=True,filter_barriers={len(load):1},register_bytes=True)
            native_options={name:value['local'] for name,value in native.pop('options').items()}
            tree=native.pop('history');history={name:tree[name] for name in ['seq_cur','seq_last','save_cur','save_last','time_cur']}
            files=[root/'vim-input',other,saved,prepared];native_files={path.name:list(path.read_bytes()) for path in files}
            (root/'vim-input').write_text('seed\n');other.write_bytes(source);saved.unlink()
            program={'commands':['set nostmp'],'keys':keys,'time_steps':{'0':1},'observe_native_codepoints':True,'observe_file_options':True,'observe_register_bytes':True,'byte_registers':[['a',list(register),'v']]}
            (root/'program').write_text(json.dumps(program))
            process=subprocess.run(['target/debug/examples/ex-driver',str(root/'vim-input'),str(root/'program'),'--commands'],capture_output=True,text=True,timeout=10)
            assert process.returncode==0,process.stderr
            rust=json.loads(process.stdout.splitlines()[-1]);rust_options=rust.pop('file_options');rust_history=rust.pop('history')
            rust_files={path.name:list(path.read_bytes()) if path.exists() else None for path in files}
            row.update(native=native,rust=rust,native_options=native_options,rust_options=rust_options,native_history=history,rust_history=rust_history,native_files=native_files,rust_files=rust_files)
            row['matched']=native==rust and native_options==rust_options and history==rust_history and native_files==rust_files
            if not row['matched']:failures.append(row)
            print(index,command,repr(suffix),'matched',row['matched'],flush=True)
        except Exception as error:
            row['error']=str(error);raise
        finally:output.write_text(json.dumps({'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False,indent=2))
assert len(rows)==192 and not failures,len(failures)
print('Native UTF8 complete states/history/physical file bytes matched',len(rows))
