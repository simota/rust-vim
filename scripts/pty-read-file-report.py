#!/usr/bin/env python3
"""通常readの挿入位置による報告保持を全画面・独立保存byteで比較する。"""
import importlib.util,json,os,sys
from pathlib import Path
sys.dont_write_bytecode=True
spec=importlib.util.spec_from_file_location('report',Path('scripts/pty-global-read-report.py').resolve());report=importlib.util.module_from_spec(spec);spec.loader.exec_module(report);report.OTHER=b'unused\n'
original=b'abcdef\nnext\nlast\n'
cases=[('current',[],'read <other>'),('before',[],'0read <other>'),('last',[],'$read <other>'),('compound',[],'/./;/./read <other>'),('configured',[],'read ++ff=unix <other>')]
output=Path(os.environ.get('RV_READ_FILE_REPORT_OBSERVATIONS','target/read-file-report-pty.json'));rows=[]
for name,commands,query in cases:
    prelude=b''.join((':'+command+'\r').encode() for command in commands)
    case=(name,original,prelude,(':'+query+'\r').encode(),False)
    def ready(screen):return any(row=='unused' for row in screen['rows'])
    def finish(screen):return b'q' if '-- More --' in screen['rows'][-1] else (b'\r' if 'Press ENTER' in screen['rows'][-1] else b'')
    following=([b'G'] if name in ['many-finish','many-bar-finish','bar-many-finish','bar-many-tail-finish'] else [])+[finish,b'\x0c']
    native=report.observe(case,b'',True,following=following,ready=ready)
    rust=report.observe(case,b'',False,following=following,ready=ready)
    differences=[key for key in ['post','acknowledged','following','source','saved','exit','restored'] if native[key]!=rust[key]]
    rows.append({'name':name,'commands':commands,'query':query,'native':native,'rust':rust,'differences':differences});output.parent.mkdir(parents=True,exist_ok=True);output.write_text(json.dumps(rows))
    expected={'current':b'abcdef\nunused\nnext\nlast\n','before':b'unused\nabcdef\nnext\nlast\n','last':b'abcdef\nnext\nlast\nunused\n','compound':b'abcdef\nnext\nlast\nunused\n','configured':b'abcdef\nunused\nnext\nlast\n'}[name]
    for value in [native,rust]:assert bytes(value['source'])==original and bytes(value['saved'])==expected and value['exit']==0 and value['restored']
    print(name,differences,flush=True)
assert len(rows)==5 and not any(row['differences'] for row in rows)
