#!/usr/bin/env python3
"""確認付き置換の回答、継続、undoを固定Vimの全状態へ照合する。"""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
from differential import vim_state

vim=shutil.which('vim')
version=subprocess.check_output([vim,'--version'],text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
marks='ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>'
cases=[]
for answers in ['yyyy','nnnn','a','q','l','nq','ynq','ynl','yyq']:
    for tail in ['', 'u','u\x12']:
        cases.append(('xx\nxx',':%s/x/ZZ/gc\r'+answers+tail,None))
patterns=[
    ('x x\nxx','x','Z','gc'),
    ('x x\nxx','x','Z','c'),
    ('日本\n日語','日','本','gc'),
    ('e\u0301x\nx','.',r'[&]','gc'),
    ('x\ny\nx\ny',r'x\ny','Z','gc'),
    ('x\ny\nx\ny',r'x\n\zsy','Z','gc'),
    ('a\nb\na\nb',r'a\ze\nb','Z','gc'),
    ('x x\nx','x',r'A\rB','gc'),
    ('ab\nc','^','-','gc'),
    ('ab\nc','$','-','gc'),
    ('ab\nc',r'\zs','-','gc'),
    ('xax\nx',r'x*','-','gc'),
    ('x\nx',r'\(x\)',r'[\1&]','gc'),
    ('a\nb\nc',r'\n','-','gc'),
    ('x\nx',r'\_.',r'\u&','gc'),
]
for initial,pattern,replacement,flags in patterns:
    for answer in ['a','q','l']:
        for tail in ['', 'u','u\x12']:
            cases.append((initial,':%s/'+pattern+'/'+replacement+'/'+flags+'\r'+answer+tail,None))
for answers in ['aa','aq','qq','ll']:
    for tail in ['', 'u','u\x12']:
        cases.append(('xx\ny\nxx',':g/x/s/x/Z/gc\r'+answers+tail,None))
for body in [':%s/x/Z/gc\r',':%s/x/Z/gc\ryq',':%s/x/Z/gc | normal! A!\ryq']:
    for tail in ['', 'u','u\x12']:
        cases.append(('xx\nxx',tail,body))
for flags in ['n','nc','cc']:
    cases.append(('xx\nxx',':%s/x/Z/'+flags+'\r',None))
assert len(cases) == 186
for initial, pattern, replacement, flags in patterns:
    for answers in ['yq', 'ynq', 'nl']:
        for tail in ['', 'u', 'u\x12']:
            cases.append((initial, ':%s/' + pattern + '/' + replacement + '/' + flags + '\r' + answers + tail, None))
for answers in ['\x1b', 'y\x1b', '\x03', 'y\x03', '\x05\x19yq', '?yq']:
    for tail in ['', 'u', 'u\x12']:
        cases.append(('xx\nxx', ':%s/x/ZZ/gc\r' + answers + tail, None))
for answers in ['q', 'yq', '\x1b']:
    for tail in ['', 'u', 'u\x12']:
        cases.append(('xx\nxx', ':s/x/Z/gc | normal! A!\r' + answers + tail, None))
for flags in ['gcp', 'gc#', 'gcl', 'gce', 'gcc', 'gc 2']:
    for answers in ['a', 'q', 'yq']:
        cases.append(('xx\nxx', ':s/x/Z/' + flags + '\r' + answers, None))
for keys in [':s/x/Z/gc\ra:s/x/Q/&\ra', ':s/missing/Z/ec\r', ':s/missing/Z/c\r',
             ':s/x/Z/gc\rq:&\ra', ':s/x/Z/gc\ryq:~\ra']:
    cases.append(('xx\nxx', keys, None))
for alias in ['&', '~']:
    for flags in ['', '&', 'g', 'c', 'gc', 'r', 'n']:
        for tail in ['', 'u', 'u\x12']:
            answers = 'a' if flags in ['&', 'c', 'gc'] else ''
            cases.append(('xx\nxx', ':s/x/Z/gc\rq:' + alias + flags + '\r' + answers + tail, None))
for answers in ['a', 'yq', 'l']:
    for tail in ['', 'u', 'u\x12']:
        cases.append(('xx\nxx', 'majmbgg:%s/x/A\\rB/gc\r' + answers + tail, None))
for answers in ['a', 'yq', 'nnnn', 'l']:
    for tail in ['', 'u', 'u@a']:
        cases.append(('xx\nxx', 'qa:%s/x/Z/gc\r' + answers + 'q' + tail, None))
for command, answers in [(r'%s/x/A\rB/gc', 'a'), (r'%s/x/A\rB/gc', 'yq'),
                         ('g/x/s/x/Z/gc', 'aa'), ('g/x/s/x/Z/gc', 'yqaa')]:
    cases.append(('xx\nxx', 'qa:' + command + '\r' + answers + 'qu@a', None))
for prelude in ['Ggg', 'Gggll']:
    for initial, answers_set in [('xx\ny\nxx', ['aa', 'qq', 'll']), ('xx\ny\ny', ['a', 'q', 'l'])]:
        for answers in answers_set:
            for tail in ['', 'u', 'u\x12']:
                cases.append((initial, prelude + ':g/x/s/x/Z/gc\r' + answers + tail, None))
for alias in ['&', '~']:
    for tail in ['', 'u', 'u\x12']:
        cases.append(('xx\nxx', ':s/x/Z/\r:' + alias + '!\r' + tail, None))
observations=[]
failures=[]
for index,(initial,keys,script) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-confirm-') as directory:
        root=Path(directory)
        Path('/tmp/rust-vim-confirm-current-case.json').write_text(json.dumps({'case':index,'initial':initial,'keys':keys,'script':script,'directory':str(root)},ensure_ascii=False))
        # 混在回答が先に尽きた候補を越えると、q等がNormalの追加入力待ちになる。
        # 元186入力はそのまま、追加入力は両実装へ同じ観測用Escapeを配送する。
        observed_keys = keys + ('\x1b' if index >= 186 else '')
        try:
            reference=vim_state(initial,observed_keys,root,observed_registers='.:/%#',observed_marks=marks,script_input=script)
        except Exception as error:
            Path('/tmp/rust-vim-confirm-partial-differential.json').write_text(json.dumps({'observed':len(observations),'observations':observations,'failures':failures,'interrupted_case':index,'error':repr(error)},ensure_ascii=False))
            raise
        source=root/'vim-input'
        native_file=source.read_bytes()
        source.write_text(initial+('\n' if initial else ''))
        program={'commands':[] if script is None else ['normal! '+script],'keys':observed_keys}
        (root/'program.json').write_text(json.dumps(program))
        actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(source),str(root/'program.json'),'--commands'],text=True,timeout=10))
        item={'case':index,'initial':initial,'keys':keys,'script':script,'observation_escape':index >= 186,'native':reference,'rust':actual,'native_file':list(native_file),'rust_file':list(source.read_bytes())}
        observations.append(item)
        if reference!=actual or native_file!=source.read_bytes():
            failures.append(item)
            if len(failures)==1:Path('/tmp/rust-vim-confirm-first-failure.json').write_text(json.dumps(item,ensure_ascii=False,indent=2))
        if index%20==0:print(f'confirm {index}/{len(cases)}, failures {len(failures)}',flush=True)
Path('target/substitute-confirm-differential.json').write_text(json.dumps({'vim_version':version,'vim_executable':vim,'observed':len(cases),'observations':observations,'failures':failures},ensure_ascii=False))
assert len(cases)==len(observations)==480
assert not failures,[item['case'] for item in failures]
print(f'Substitute confirmation: {len(cases)} complete states and file bytes matched')
