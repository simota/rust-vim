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
duplicate = 'E227: mapping already exists for '
global_duplicate = 'E225: global mapping already exists for '
acknowledgement = 'Press ENTER or type command to continue'
long_lhs = 'Q' * 50
validation += [
    ('unique-global', ['nmap Q x'], 'nmap <unique> Q y|set number', duplicate + 'Q'),
    ('unique-local', ['nmap <buffer> Q x'], 'nmap <buffer> <unique> Q y', duplicate + 'Q'),
    ('unique-global-local', ['nmap Q x'], 'nmap <buffer> <unique> Q y', global_duplicate + 'Q'),
    ('unique-both', ['nmap Q x', 'nmap <buffer> Q l'], 'nmap <buffer> <unique> Q y',
     global_duplicate + 'Q'),
    ('unique-space', ['nmap a<Space>b x'], 'nmap <unique> a<Space>b y', duplicate + 'a b'),
    ('unique-unicode', ['nmap 日Ā x'], 'nmap <unique> 日Ā y', duplicate + '日Ā<fe>X'),
    ('unique-control', ['nmap <C-A> x'], 'nmap <unique> <C-A> y', duplicate + '^A'),
    ('unique-primary-only', ['nmap <C-A> x', 'nunmap \x16\x01'], 'nmap <unique> <C-A> y',
     duplicate + '<80><fc>^DA'),
    ('unique-alt', ['nmap <A-q> x'], 'nmap <unique> <A-q> y', duplicate + 'ñ'),
    ('unique-null', ['nmap <Nul> x'], 'nmap <unique> <Nul> y', duplicate + '<80><ff>X'),
    ('unique-f2', ['nmap <F2> x'], 'nmap <unique> <F2> y', duplicate + '<80>k2'),
    ('unique-mod-f2', ['nmap <C-F2> x'], 'nmap <unique> <C-F2> y',
     duplicate + '<80><fc>^D<80>k2'),
    ('unique-long-global', [f'nmap {long_lhs} x'], f'nmap <unique> {long_lhs} y',
     duplicate + long_lhs),
    ('unique-long-buffer', [f'nmap {long_lhs} x'], f'nmap <buffer> <unique> {long_lhs} y',
     global_duplicate + long_lhs),
    ('unique-mac-return', ['set ff=mac', 'nmap <CR> x'], 'nmap <unique> <CR> y',
     duplicate + '^J'),
]
for width in (79, 80, 81):
    lhs = 'Q' * (width - len(duplicate))
    validation.append((f'unique-width-{width}', [f'nmap {lhs} x'], f'nmap <unique> {lhs} y',
                       duplicate + lhs))
diagnostics = {name: error for name, _, _, error in validation}
cases += [(name, commands, query) for name, commands, query, _ in validation]
termcap_cases = [
    ('termcap-lhs', [], 'nmap <t_zz> x|set nu'),
    ('termcap-rhs', [], 'nmap Q <t_zz>|set nu'),
    ('termcap-both', [], 'nmap <t_zz> <t_zZ>|set nu'),
    ('termcap-twice', [], 'nmap <t_zz><t_zz> x|set nu'),
    ('termcap-simplified', [], 'nmap <C-H><t_zz> x|set nu'),
    ('termcap-query', [], 'nmap <t_zz>|set nu'),
    ('termcap-unmap-missing', [], 'nunmap <t_zz>|set nu'),
    ('termcap-unmap-present', ['nmap \x16<t_zz> x'], 'nunmap <t_zz>|set nu'),
    ('termcap-silent', [], 'silent nmap <t_zz> x|set nu'),
    ('termcap-silent-bang', [], 'silent! nmap <t_zz> x|set nu'),
    ('termcap-output-string', [], 'nmap <t_ce> x|set nu'),
    ('termcap-output-number', [], 'nmap <t_Co> x|set nu'),
    ('termcap-suffix', ['set t_zz=ZZ'], 'nmap <*t_zzsuffix> x|set nu'),
    ('termcap-disabled', ['set cpo+=<'], 'nmap <t_zz> x|set nu'),
    ('termcap-special', ['set cpo+=<'], 'nmap <special> <t_zz> x|set nu'),
    ('termcap-unknown-named-key', [], 'nmap <F999> x|set nu'),
]
cases += termcap_cases
output=Path(os.environ.get('RV_MAPPING_LIST_PTY_OBSERVATIONS','target/mapping-list-pty.json'));rows=[]
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('mapping-list-native.json').read_text(encoding='utf-8'))
for name,commands,query in cases:
    prelude=b''.join((':'+command+'\r').encode() for command in commands)
    case=(name,original,prelude,(':'+query+'\r').encode(),False)
    def ready(screen):
        if name in diagnostics:
            error = diagnostics[name]
            if name in ('unique-long-global', 'unique-long-buffer', 'unique-width-80', 'unique-width-81'):
                return (screen['rows'][-1] == acknowledgement and
                        ''.join(screen['rows'][-3:-1]) == error)
            return screen['rows'][-1] == error
        if name.startswith('c1-term-'):return any(row.endswith('CUSTOM') and '   ' in row for row in screen['rows'])
        header='n  ' if name.startswith('c1-') else 'n  Q'
        return any(header in row or 'No mapping found' in row or '-- More --' in row for row in screen['rows'])
    def finish(screen):return b'q' if '-- More --' in screen['rows'][-1] else (b'\r' if 'Press ENTER' in screen['rows'][-1] else b'')
    following=([b'G'] if name=='long-bar-finish' else [])+[finish,b'\x0c']
    if name.startswith('termcap-'):
        following = [b':nmap\r', b':set nu?\r']
        ready = None
    native=report.observe(case,b'',True,following=following,ready=ready)
    rust=report.observe(case,b'',False,following=following,ready=ready)
    differences=[key for key in ['post','acknowledged','following','source','saved','exit','restored'] if native[key]!=rust[key]]
    rows.append({'name':name,'commands':commands,'query':query,'native':native,'rust':rust,'differences':differences});output.parent.mkdir(parents=True,exist_ok=True);output.write_text(json.dumps(rows))
    expected=b'next\nlast\n' if name=='long-bar-finish' else original
    if name == 'unique-mac-return':
        expected = expected.replace(b'\n', b'\r')
    for value in [native,rust]:assert bytes(value['source'])==original and bytes(value['saved'])==expected and value['exit']==0 and value['restored']
    print(name,differences,flush=True)
    expected_state = fixed.pop(name)
    for editor, state in zip(('native', 'rust'), (native, rust), strict=True):
        snapshot = {field: state[field] for field in ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')}
        assert snapshot == expected_state, ('fixed mapping-list', name, editor, expected_state, snapshot)
assert len(rows)==59 and not any(row['differences'] for row in rows)
assert not fixed, ('unused fixed terminal observations', list(fixed))
