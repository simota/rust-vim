#!/usr/bin/env python3
"""通常global printのMore停止・継続・取消を全画面と保存まで比較する。"""
import sys,json,importlib.util,os
from pathlib import Path
sys.dont_write_bytecode=True
p=Path('scripts/pty-global-read-report.py').resolve();spec=importlib.util.spec_from_file_location('report',p);report=importlib.util.module_from_spec(spec);spec.loader.exec_module(report)
report.OTHER=b'unused\n'
output=Path(os.environ.get('RV_GLOBAL_PRINT_OBSERVATIONS','target/global-print-pty.json'));output.parent.mkdir(parents=True,exist_ok=True);rows=[]
original=b''.join(f'a{i:02}\n'.encode() for i in range(30))
for response in [b'q',b' ',b'j']:
 case=('global-print-'+response.hex(),original,b':set noro\r',b':g/^a/p\r',False)
 def respond(screen):return response if '-- More --' in screen['rows'][-1] else b''
 def acknowledge(screen):return b'\r' if 'Press ENTER' in screen['rows'][-1] else b''
 def finish(screen):return b'q' if '-- More --' in screen['rows'][-1] else b''
 following=[respond,finish,acknowledge,b'\x0c']
 native=report.observe(case,b'',True,following=following,ready=lambda screen:'-- More --' in screen['rows'][-1])
 actual=report.observe(case,b'',False,following=following,ready=lambda screen:'-- More --' in screen['rows'][-1])
 differences=[k for k in ['saved','source','exit','restored','post','acknowledged','following'] if native[k]!=actual[k]]
 rows.append({'response':list(response),'native':native,'rust':actual,'differences':differences});output.write_text(json.dumps(rows))
 for value in [native,actual]:assert bytes(value['saved'])==original and bytes(value['source'])==original and value['exit']==0 and value['restored']
 print(list(response),differences,flush=True)
assert not any(row['differences'] for row in rows)
