#!/usr/bin/env python3
""":global/:vglobalの2パス/行印/undoを固定Vimの全状態へ照合する。"""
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
for initial,pattern in [(' x1\n y\n x2\n x3','x'), (' 日1\n かな\n 日2\n 日3','日')]:
    for name in ['g','global','g!','v','vglobal']:
        for span in ['', '%','2,4']:
            for operation in ['d','t$','m0','normal! xx','normal! oX','s/./X/g','y a','normal! A!']:
                for tail in ['', 'u', 'u\x12']:
                    cases.append((initial,'ggmaGmbggjll:'+span+name+'/'+pattern+'/'+operation+'\r',tail))
for command in [
    'g/x/', 'g/x', 'g/x/p', 'g/missing/d', 'v/./d', 'g//d',
    'v!/x/d', 'g', 'g/[/d', r'g\&d', r'g\qd',
    'g/x/v/2/d', 'g/x/g/2/d', 'g/x/%v/2/normal! A!',
    'g/x/1g/x/d', 'g/x/s/x/Z/ | nosuch', 'g/x/s/1/Z/',
    'g/x/normal! :w\rxx', 'g/x/w',
    'g/x/s/x/X/ | s/X/Z/', 'g/x/.,+1d', 'g/x/1,2m$',
    r'g/x/s/x/\rX/', r'g/x/s/\n//',
    r'g/x\n/d', r'g/x\n\zsy/d', r'g/x\_.\{-}2/d',
    r'g/\%2l/d', r'g/\%V./d', r'g/[x/]/d',
    'g#x#d', 'g!x!d', '0g/x/d',
]:
    for tail in ['', 'u', 'u\x12']:
        cases.append(('x1\ny\nx2\nx3','ggmaGmbggjll:'+command+'\r',tail))
for before,command in [
    ('/x\r','g//d'), ('?x\r',r'g\?d'),
    (':s/x/X/\r',r'g\&d'), (':s/x/X/\r','g/y/ | s'),
    (':s/x/X/\r',r'g\&normal! A!'),
    ('','g/./d'), ('','v/x/normal! A!'),
]:
    for tail in ['', 'u', 'u\x12']:
        initial = '' if before=='' else 'x1\ny\nx2\nx3'
        cases.append((initial,before+':'+command+'\r',tail))
# 元840入力を先頭に維持し、空print継続、行印の消滅、途中のundo等を追加する。
for command in [
    'g/x/ | s/x/Z/', 'g/x/p | s/x/Z/', 'g/x/print | normal! A!',
    'g/x/normal! u', 'g/x/normal! u\x12', 'g/x/normal! 3i!',
    'g/x/normal! oX\x1bkdd', 'g/x/normal! dd', 'g/x/normal! Vjd',
    'g/x/1,$d', 'g/x/+1m0', 'g/x/.,+1m$', 'g/x/1,3t0',
    'g/x/s/./X/ | g/X/normal! A!',
    r'g/x\n/d', r'g/x\n\zsy/normal! A!',
]:
    for tail in ['', 'u', 'u\x12']:
        cases.append(('  x1\ny\n x2\n x3','ggmaGmbggA!\x1b:'+command+'\r',tail))
# Visualが残った後のuと、変更なしのundo予約/Unicode byte列/ドット反復。
for initial in ['ABC','already','ÜÉ','  ABC\n DEF','AΣİ\nẞZ','']:
    for body in ['vu','vlu','Vju','Gvku']:
        for tail in ['', 'u', 'u\x12']:
            cases.append((initial,body,tail))
for body in ['Vuj.','vluj.','Vuj..']:
    for tail in ['', 'u', 'u\x12']:
        cases.append(('ABC\nDEF\nGHI',body,tail))
observations=[]
failures=[]
for index,(initial,body,tail) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-global-') as directory:
        root=Path(directory)
        registers=[['a','2x','v']]
        Path('/tmp/rust-vim-global-current-case.json').write_text(json.dumps({'case':index,'initial':initial,'body':body,'tail':tail,'directory':str(root)},ensure_ascii=False))
        try:
            reference=vim_state(initial,tail,root,initial_registers=registers,observed_registers='.:/%#',observed_marks=marks,script_input=body,clear_observation_range=True)
        except Exception as error:
            Path('/tmp/rust-vim-global-partial-differential.json').write_text(json.dumps({'observed':len(observations),'observations':observations,'failures':failures,'interrupted_case':index,'error':repr(error)},ensure_ascii=False))
            raise
        source=root/'vim-input'
        native_file=source.read_bytes()
        source.write_text(initial+('\n' if initial else ''))
        program={'registers':registers,'commands':['normal! '+body],'keys':tail,'finish_visual_observation':True}
        (root/'program.json').write_text(json.dumps(program))
        actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(source),str(root/'program.json'),'--commands'],text=True,timeout=10))
        item={'case':index,'initial':initial,'body':body,'tail':tail,'native':reference,'rust':actual,'native_file':list(native_file),'rust_file':list(source.read_bytes())}
        observations.append(item)
        if reference!=actual or native_file!=source.read_bytes():
            failures.append(item)
            if len(failures)==1:Path('/tmp/rust-vim-global-first-failure.json').write_text(json.dumps(item,ensure_ascii=False,indent=2))
        if index%100==0:print(f'global {index}/{len(cases)}, failures {len(failures)}',flush=True)
Path('target/global-differential.json').write_text(json.dumps({'vim_version':version,'vim_executable':vim,'observed':len(cases),'observations':observations,'failures':failures},ensure_ascii=False))
assert len(cases)==len(observations)==969
assert not failures,failures[:1]
print(f'Ex global: {len(cases)} complete states and file bytes matched')
