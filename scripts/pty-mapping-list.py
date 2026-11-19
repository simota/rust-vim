#!/usr/bin/env python3
"""mapping照会の短/複数/長出力を全画面・ACK・保存まで比較する。"""
import importlib.util,json,os,sys
from pathlib import Path
sys.dont_write_bytecode=True
spec=importlib.util.spec_from_file_location('report',Path('scripts/pty-global-read-report.py').resolve());report=importlib.util.module_from_spec(spec);spec.loader.exec_module(report);report.OTHER=b'unused\n'
original=b'abcdef\nnext\nlast\n'
cases=[('single',['nmap Q x'],'nmap Q'),('local',['nmap Q x','nmap <buffer> Q y'],'nmap Q'),('empty',[],'nmap Z'),('long',[f'nmap Q{i:02} x' for i in range(30)],'nmap')]
long_commands=[f'nmap Q{i:02} x' for i in range(30)]
cases += [('long-bar-cancel',long_commands,'nmap | d'),('long-bar-finish',long_commands,'nmap | d'),('long-nomore',['set nomore']+long_commands,'nmap')]
cases += [(f'width-{17+size}',['nnoremap Q '+('x'*size)],'nmap Q') for size in [62,63,64]]
cases += [('c1-single',['nmap <Char-128> x'],'nmap'),('c1-multiple',['nmap <Char-128> x','nmap Q y'],'nmap'),('c1-first',['nmap <Char-128> x','nmap 日本 y'],'nmap')]
cases += [(f'c1-term-{value}',[f'set <Char-{value}>=CUSTOM'],f'set <Char-{value}>?') for value in [128,159]]
missing = 'E31: No such mapping'
invalid = 'E474: Invalid argument'
invalid_lhs = 'Q' * 51
validation = [
    ('missing-global', ['nmap Q x'], 'nunmap Z|set number', missing),
    ('missing-local-empty', ['nmap Q x'], 'nunmap <buffer> Q', missing),
    ('missing-local-other', ['nmap <buffer> Q x'], 'nunmap <buffer> Z', missing),
    ('unmap-no-lhs', ['nmap Q x'], 'nunmap', invalid),
    ('unmap-no-local-lhs', ['nmap <buffer> Q x'], 'nunmap <buffer>', invalid),
    ('clear-global-extra', ['nmap Q x'], 'nmapclear Q', invalid),
    ('clear-local-extra', ['nmap <buffer> Q x'], 'nmapclear <buffer> Q', invalid),
    ('define-too-long', [], f'nmap {invalid_lhs} x', invalid),
    ('query-too-long', [], f'nmap {invalid_lhs}', invalid),
    ('unmap-too-long', [], f'nunmap {invalid_lhs}', invalid),
]
diagnostics = {name: error for name, _, _, error in validation}
cases += [(name, commands, query) for name, commands, query, _ in validation]
output=Path(os.environ.get('RV_MAPPING_LIST_PTY_OBSERVATIONS','target/mapping-list-pty.json'));rows=[]
for name,commands,query in cases:
    prelude=b''.join((':'+command+'\r').encode() for command in commands)
    case=(name,original,prelude,(':'+query+'\r').encode(),False)
    def ready(screen):
        if name in diagnostics:
            return screen['rows'][-1] == diagnostics[name]
        if name.startswith('c1-term-'):return any(row.endswith('CUSTOM') and '   ' in row for row in screen['rows'])
        header='n  ' if name.startswith('c1-') else 'n  Q'
        return any(header in row or 'No mapping found' in row or '-- More --' in row for row in screen['rows'])
    def finish(screen):return b'q' if '-- More --' in screen['rows'][-1] else (b'\r' if 'Press ENTER' in screen['rows'][-1] else b'')
    following=([b'G'] if name=='long-bar-finish' else [])+[finish,b'\x0c']
    native=report.observe(case,b'',True,following=following,ready=ready)
    rust=report.observe(case,b'',False,following=following,ready=ready)
    differences=[key for key in ['post','acknowledged','following','source','saved','exit','restored'] if native[key]!=rust[key]]
    rows.append({'name':name,'commands':commands,'query':query,'native':native,'rust':rust,'differences':differences});output.parent.mkdir(parents=True,exist_ok=True);output.write_text(json.dumps(rows))
    expected=b'next\nlast\n' if name=='long-bar-finish' else original
    for value in [native,rust]:assert bytes(value['source'])==original and bytes(value['saved'])==expected and value['exit']==0 and value['restored']
    print(name,differences,flush=True)
assert len(rows)==25 and not any(row['differences'] for row in rows)
