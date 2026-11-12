#!/usr/bin/env python3
"""SHELLの非標準UTF8値をNative/Mainの全画面・保存・TTYで比較する。"""
import importlib.util,json,os,sys
from pathlib import Path
sys.dont_write_bytecode=True
spec=importlib.util.spec_from_file_location('report',Path('scripts/pty-global-read-report.py').resolve());report=importlib.util.module_from_spec(spec);spec.loader.exec_module(report);report.OTHER=b'unused\n'
original=b'abcdef\nnext\nlast\n';rows=[]
for index,value in enumerate([b'\xf4\x90\x80\x80',b'a\xf4\x90\x80\x80b',b'\xc1\x81',b'\xf8\x88\x80\x80\x80',b'\xfc\x84\x80\x80\x80\x80',b'a\xf8\x88\x80\x80\x80b',b'a\xfc\x84\x80\x80\x80\x80b',b'\xfc\x80\x84\x90\x80\x80',b'\xf8\x80\x80\x81\x81']):
 os.environb[b'SHELL']=value
 case=('raw-shell-'+str(index),original,b'',b':set sh?\r',False)
 def ready(screen):return any('shell=' in row for row in screen['rows'])
 def finish(screen):return b'\r' if 'Press ENTER' in screen['rows'][-1] else b''
 native=report.observe(case,b'',True,following=[finish,b'\x0c'],ready=ready)
 rust=report.observe(case,b'',False,following=[finish,b'\x0c'],ready=ready)
 row={'name':case[0],'shell_bytes':list(value),'native':native,'rust':rust,'differences':[key for key in ['post','acknowledged','following','source','saved','exit','restored'] if native[key]!=rust[key]]};rows.append(row)
 output=Path(os.environ.get('RV_RAW_OPTION_OBSERVATIONS','target/option-string-raw-pty.json'));output.parent.mkdir(parents=True,exist_ok=True);output.write_text(json.dumps(rows))
 for side in ['native','rust']:assert bytes(row[side]['source'])==bytes(row[side]['saved'])==original and row[side]['exit']==0 and row[side]['restored']
 print(row['name'],row['differences'],flush=True)
assert len(rows)==9 and not any(row['differences'] for row in rows)
