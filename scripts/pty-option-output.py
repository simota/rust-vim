#!/usr/bin/env python3
"""set照会の行表示と同一コマンド/bar後続を全画面・保存まで比較する。"""
import importlib.util,json,os,sys
from pathlib import Path
sys.dont_write_bytecode=True
spec=importlib.util.spec_from_file_location('report',Path('scripts/pty-global-read-report.py').resolve());report=importlib.util.module_from_spec(spec);spec.loader.exec_module(report);report.OTHER=b'unused\n'
original=b'abcdef\nnext\nlast\n'
cases=[('single',[],'set sw?'),('two',[],'set sw? nu?'),('many',[],'set '+'sw? '*30),('many-cancel',[],'set '+'sw? '*30+'nu'),('many-finish',[],'set '+'sw? '*30+'nu')]
cases += [('many-bar-cancel',[],'set '+'sw? '*30+' | set nu'),('many-bar-finish',[],'set '+'sw? '*30+' | set nu')]
cases += [(f'width-{15+size}',['set shcf='+('x'*size)],'set shcf?') for size in [64,65,66]]
cases += [('nomore',['set nomore'],'set '+'sw? '*30),('c1',['set <Char-128>=CUSTOM <Char-159>=CUSTOM'],'set <Char-128>? <Char-159>?')]
cases += [(f'wide-{size}',['set shcf='+('界'*size)],'set shcf?') for size in [32,33]]
cases += [('two-mutate',[],'set sw? nu? nu'),('two-bar-mutate',[],'set sw? nu? | set nu')]
output=Path(os.environ.get('RV_OPTION_OUTPUT_OBSERVATIONS','target/option-output-pty.json'));rows=[]
for name,commands,query in cases:
    prelude=b''.join((':'+command+'\r').encode() for command in commands)
    case=(name,original,prelude,(':'+query+'\r').encode(),False)
    def ready(screen):return any('shiftwidth=' in row or 'shellcmdflag=' in row or ('CUSTOM' in row and '   ' in row) or '-- More --' in row for row in screen['rows'])
    def finish(screen):return b'q' if '-- More --' in screen['rows'][-1] else (b'\r' if 'Press ENTER' in screen['rows'][-1] else b'')
    following=([b'G'] if name in ['many-finish','many-bar-finish'] else [])+[finish,b'\x0c']
    native=report.observe(case,b'',True,following=following,ready=ready)
    rust=report.observe(case,b'',False,following=following,ready=ready)
    differences=[key for key in ['post','acknowledged','following','source','saved','exit','restored'] if native[key]!=rust[key]]
    rows.append({'name':name,'commands':commands,'query':query,'native':native,'rust':rust,'differences':differences});output.parent.mkdir(parents=True,exist_ok=True);output.write_text(json.dumps(rows))
    expected=original
    for value in [native,rust]:assert bytes(value['source'])==original and bytes(value['saved'])==expected and value['exit']==0 and value['restored']
    print(name,differences,flush=True)
assert len(rows)==16 and not any(row['differences'] for row in rows)
