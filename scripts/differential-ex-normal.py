#!/usr/bin/env python3
""":normalの実入力キュー/範囲/undoを固定Vimの全状態へ照合する。"""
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
for initial in ['abc\ndef\nghi','日本語\nかな\n終','a\nb\nc']:
    for name in ['normal','norm','normal!','norm!']:
        for span in ['', '%','1,2']:
            for body in ['x','xx','dd','iX','oX','A!','d','r','vly','0yyp','@a']:
                command='jll:'+span+name+' '+body+'\r'
                for tail in ['', 'u', 'u\x12']:
                    cases.append((initial,command,tail))
# 明示Escape、検索/Ex入力、入れ子、非同期保存、エラー後の残りのキー。
for body in ['iX\x1bx', ':normal! iX\rxx', 'qaix\x1bq@a', 'r\x1bx',
             '/ef', ':set ic', ':w\rx', ':normal! :w\r\rxx',
             ':1,3normal! dd\r', 'iX\x03x', '\x03xx', '\x00xx']:
    cases.append(('abc\ndef\nghi',body,''))
for body in ['@aqbq','@aqbix\x1bq']:
    cases.append(('abc\ndef\nghi',body,''))
for body in [':%normal! v\r',':%normal! V\r']:
    cases.append(('abc\ndef\nghi',body,'\x1b'))
for body in ['ll:normal j\rj', '$:normal! j\rj',':%normal! j\r',':1,2normal! $j\r']:
    for tail in ['', 'u', 'u\x12']:cases.append(('abcdef\nx\nabcdef',body,tail))
for body in ['x:w\rx',':w\rxx']:
    for tail in ['', 'u', 'u\x12']:cases.append(('abc\ndef\nghi',body,tail))
for body in ['jll:0normal x\r','jll:2normal! x\r',"ggmajmbGmc:'a,'cnormal! x\r"]:
    for tail in ['', 'u', 'u\x12']:cases.append(('abc\ndef\nghi',body,tail))
for body in [':normal x\r',':%normal! dd\r',':normal! iX\r']:
    for tail in ['', 'u', 'u\x12']:cases.append(('',body,tail))
for name in ['normal','normal!']:
    for span in ['', '%']:
        for body in ['3iX','2aX','2oX','3rX']:
            for tail in ['', 'u', 'u\x12']:
                cases.append(('abc\ndef\nghi','jll:'+span+name+' '+body+'\r',tail))
observations=[]
failures=[]
for index,(initial,body,tail) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-normal-') as directory:
        root=Path(directory)
        registers=[['a','2x','v']]
        reference=vim_state(initial,tail,root,initial_registers=registers,observed_registers='.:/%#',observed_marks=marks,script_input=body)
        source=root/'vim-input'
        native_file=source.read_bytes()
        source.write_text(initial+('\n' if initial else ''))
        program={'registers':registers,'commands':['normal! '+body],'keys':tail}
        (root/'program.json').write_text(json.dumps(program))
        actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(source),str(root/'program.json'),'--commands'],text=True,timeout=10))
        item={'case':index,'initial':initial,'body':body,'tail':tail,'native':reference,'rust':actual,'native_file':list(native_file),'rust_file':list(source.read_bytes())}
        observations.append(item)
        if reference!=actual or native_file!=source.read_bytes():
            failures.append(item)
            if len(failures)==1:Path('/tmp/rust-vim-ex-normal-first-failure.json').write_text(json.dumps(item,ensure_ascii=False,indent=2))
        if index%100==0:print(f'normal {index}/{len(cases)}, failures {len(failures)}',flush=True)
Path('target/ex-normal-differential.json').write_text(json.dumps({'vim_version':version,'vim_executable':vim,'observed':len(cases),'observations':observations,'failures':failures},ensure_ascii=False))
assert len(cases)==len(observations)==1288
assert not failures,failures[:1]
print(f'Ex normal: {len(cases)} complete states and file bytes matched')
