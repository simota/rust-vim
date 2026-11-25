#!/usr/bin/env python3
"""mapping照会の全文字列を、固定Vimのredir出力へ比較する。"""
import json,os,subprocess,tempfile
from pathlib import Path
cases=[]
for prefix in ['', 'n','v','x','s','o','i','c','!']:
    for flag in ['map','noremap','script']:
        for scope in ['', '<buffer> ']:
            command=('noremap' if flag=='noremap' else 'map')
            name=(command+'!' if prefix=='!' else prefix+command)
            query=('map!' if prefix=='!' else prefix+'map')
            cases.append({'commands':[name+' '+scope+('<script> ' if flag=='script' else '')+'Q xy'],'query':query+' '+scope})
for lhs,rhs in [('abcdefghijklmnop','x'),('日本','かな'),('·','x'),('a<Space>b','x y'),('<Space>Q','<Space>x<Space>'),('<C-A>','<C-B>'),('<C-H>','<C-I>'),('<C-I>','<C-J>'),('<C-J>','<C-M>'),('<C-M>','<Esc>'),('<Del>','<BS>'),('<Nul>','<Nul>'),('<Up>','<Down>'),('<S-Tab>','<C-Space>'),('<C-Space>','<M-x>'),('<M-x>','<lt>'),('<Char-128>','<Bar>')]:
    cases.append({'commands':['nnoremap '+lhs+' '+rhs],'query':'nmap'})
for text in ['日本','·','á']:
    cases.append({'commands':['set ambiwidth=double','nmap '+text+' x'],'query':'nmap'})
for commands,query in [
    (['nmap Q x','nmap A y'],'nmap'),
    (['nmap Qa x','nmap Qb y'],'nmap'),
    (['nmap Qb x','nmap Qa y','nmap Qb z'],'nmap'),
    (['nmap Q x','xmap Q y','smap Q z'],'map'),
    (['map Q x','xmap Q y'],'map'),
    (['map! Q x','imap Q y'],'map!'),
    (['nmap Q x','nmap <buffer> Q y'],'nmap'),
    (['nmap Q x','nmap <buffer> A y'],'nmap'),
    (['nmap <C-A> x','nmap A y','nmap 日本 z'],'nmap'),
    (['nmap a x'],'nmap ab'),
    (['nmap ab x'],'nmap a'),
    (['nmap Q <Nop>'],'nmap Q'),
    ([], 'nmap'),
    (['nmap Q x'],'nmap R'),
]:cases.append({'commands':commands,'query':query})
cases += [{'commands':['nmap <Char-128> x','nmap Q y'],'query':'nmap'},{'commands':['nmap <Char-128> x','nmap 日本 y'],'query':'nmap'}]
for digit in range(10):
    function_key = '<F' + str(digit or 10) + '>'
    cases.append({'commands': ['nmap #' + str(digit) + ' x'], 'query': 'nmap ' + function_key})
for commands, query in [
    (['nmap #1x y'], 'nmap <F1>x'),
    (['nmap #10 y'], 'nmap <F1>0'),
    (['nmap Q#1 y'], 'nmap Q#1'),
    (['nmap Q #1'], 'nmap Q'),
    (['nmap \x16#1 x'], 'nmap \x16#1'),
    (['nmap # x'], 'nmap #'),
    (['nmap <F2> x'], 'nmap #2'),
    (['nmap <F1> x', 'nunmap #1'], 'nmap'),
    (['nmap #1 x', 'nunmap <F1>'], 'nmap'),
    (['map! #1 x'], 'imap <F1>'),
    (['nmap <buffer> #1 x'], 'nmap <buffer> #1'),
    (['set cpo+=<k', 'nmap #1 x'], 'nmap'),
    (['set t_zz=ZZ', 'nmap ZZ x'], 'nmap <t_zz>'),
    (['set t_zz=ZZ', 'nmap QZZ x'], 'nmap Q<t_zz>'),
    (['set t_zz=ZZ', 'nmap ZZa x'], 'nmap ZZa'),
    (['set t_zz=ZZ', 'nmap Q ZZ'], 'nmap Q'),
    (['set t_zz=Z', 'nmap Z x'], 'nmap'),
    (['set cpo+=k', 'set t_zz=ZZ', 'nmap ZZ x'], 'nmap ZZ'),
    (['set cpo+=k', 'set t_zz=ZZ', 'nmap Q ZZ'], 'nmap Q'),
    (['set cpo+=k', 'set t_zz=ZZ', 'nmap <t_zz> x'], 'nmap <t_zz>'),
    (['set cpo+=<k', 'set t_zz=ZZ', 'nmap <special> ZZ x'], 'nmap ZZ'),
    (['set t_zz=ZZ', 'nmap <t_zz> x', 'nunmap ZZ'], 'nmap'),
    (['set t_zz=ZZ', 'nmap <t_zz> x', 'set cpo+=k', 'nunmap ZZ'], 'nmap'),
    (['set t_zz=ZZ', 'nmap \x16ZZ x'], 'nmap'),
    (['set cpo-=B', r'set t_zz=\Z', r'nmap \Z x'], 'nmap'),
    (['set cpo-=B', 'set cpo+=k', r'set t_zz=\Z', r'nmap \Z x'], 'nmap'),
    (['nmap <Leader>Q x'], 'nmap'),
    (['nmap <LocalLeader>Q x'], 'nmap <Leader>Q'),
    (['nmap Q <lEaDeR>x'], 'nmap Q'),
    (['set cpo-=B', 'nmap <Leader>Q x'], 'nmap'),
    (['nmap \x16<Leader>Q x'], 'nmap'),
    (['set cpo+=<', 'nmap <Leader>Q x'], 'nmap'),
    (['set cpo+=<', 'nmap <special> <LocalLeader>Q x'], 'nmap'),
    (['nmap <Leader>Q x', 'nunmap <LocalLeader>Q'], 'nmap'),
    (['set t_zz=<Leader>', 'nmap <Leader> x'], 'nmap'),
]:
    cases.append({'commands': commands, 'query': query})
cases += [
    {'commands': ['nmap <t_zz> x'], 'query': 'nmap <t_zz>'},
    {'commands': ['nmap Q <t_zz>'], 'query': 'nmap Q'},
    {'commands': ['nmap <F999> x'], 'query': 'nmap <F999>'},
    {'commands': ['set t_zz=CODE', 'nmap <*t_zzSuffix_1> x'], 'query': 'nmap <t_zz>'},
]
assert len(cases)==139
output=Path(os.environ.get('RV_MAPPING_LIST_OBSERVATIONS','target/mapping-list-states.json'))
rows=[]
for index,case in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rv-mapping-list-') as directory:
        root=Path(directory)
        script="let v:errmsg=''\nfor command in "+json.dumps(case['commands'],ensure_ascii=False)+"\n silent! execute command\nendfor\nredir => listing\nsilent! execute "+json.dumps(case['query'],ensure_ascii=False)+"\nredir END\ncall writefile([json_encode({'failed':v:errmsg != '' ? v:true : v:false,'listing':listing})],'state')\nqa!\n"
        (root/'probe.vim').write_text(script)
        run=subprocess.run(['vim','-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe.vim'],cwd=root,capture_output=True,timeout=10)
        assert run.returncode==0,(index,run.stderr)
        native=json.loads((root/'state').read_text());raw_listing=native['listing'];native['listing']=native['listing'].lstrip('\n')
        result=subprocess.run(['target/debug/examples/mapping-state-driver'],input=json.dumps(case),text=True,capture_output=True,timeout=10)
        assert result.returncode==0,(index,result.stderr)
        rust=json.loads(result.stdout);rows.append({'case':index,'input':case,'native':native,'rust':rust,'native_listing_raw':raw_listing,'native_exit':run.returncode,'rust_exit':result.returncode,'differences':[] if native==rust else ['listing']})
        output.parent.mkdir(parents=True,exist_ok=True);output.write_text(json.dumps(rows,ensure_ascii=False))
        print(index,rows[-1]['differences'],flush=True)
assert not any(row['differences'] for row in rows)
