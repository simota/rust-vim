#!/usr/bin/env python3
"""Native UTF8の置換・undo/redoをu32本文/全register/mark/履歴/実byteで比較する。"""
import json, os, subprocess, tempfile
from pathlib import Path
from mapping_reference import native_state
os.environ['SHELL']='/bin/sh'
def native_utf8(value,width):
    tail=[]
    for _ in range(width-1):tail.append(0x80|(value&63));value>>=6
    return bytes([((0xff<<(8-width))&255)|value,*reversed(tail)])
values=[0,1,9,10,13,32,65,127,128,255,0x301,0x3b1,0x65e5,0xd800,0xffff,0x10000,0x10ffff,0x110000,0x200000,0x4000000,0x7fffffff]
units=[native_utf8(value,width) for width in range(2,7) for value in values if value < (1<<(5*width+1))]
assert len(units)==85
commands=[r'%s/./[&]/g',r'%s/\(.*\)/\U&/',r'%s/\(.*\)/\L&/',r'%s/\(.\)/\1\r/g',r'%s/\(\_.*\)/[&]/',r'%s/.\@=./X/g']
cases=[(unit,command,'') for unit in units for command in commands]
for unit in [units[0],b'\xe0\x80\x80',b'\xe0\x81\x81',b'\xed\xa0\x80',b'\xf4\x90\x80\x80',b'\xf8\x88\x80\x80\x80',b'\xfc\x84\x80\x80\x80\x80']:
    for command in commands[:4]:
        for suffix in ['u','u\x12']:cases.append((unit,command,suffix))
rows=[];failures=[];output=Path('target/native-utf8-state-differential.json')
for index,(unit,command,suffix) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-native-utf8-state-') as directory:
        root=Path(directory);other=root/'other';saved=root/'saved'
        source=b'A'+unit+'\u0301B\nX\n'.encode();other.write_bytes(source)
        keys=':edit! ++enc=utf-8 ++ff=unix '+str(other)+'\rG$ma:'+command+'\r'+suffix+':write! '+str(saved)+'\r'
        row={'case':index,'unit':list(unit),'command':command,'suffix':suffix};rows.append(row)
        try:
            native=native_state('seed','set nofixeol nofsync nobackup nowritebackup',keys,root,time_steps={0:1},observed_options=['ff','fenc','eol','bomb'],native_codepoints=True)
            native_options={name:value['local'] for name,value in native.pop('options').items()}
            tree=native.pop('history');history={name:tree[name] for name in ['seq_cur','seq_last','save_cur','save_last','time_cur']}
            files=[root/'vim-input',other,saved];native_files={path.name:list(path.read_bytes()) for path in files}
            (root/'vim-input').write_text('seed\n');other.write_bytes(source);saved.unlink()
            program={'commands':[],'keys':keys,'time_steps':{'0':1},'observe_native_codepoints':True,'observe_file_options':True}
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
assert len(rows)==566 and not failures,len(failures)
print('Native UTF8 complete states/history/physical file bytes matched',len(rows))
