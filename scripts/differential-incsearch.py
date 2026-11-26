#!/usr/bin/env python3
"""Vimの入力途中/確定/取消のcursor・検索値・全文・実画面スタイルを比較。"""
import errno
import fcntl
import json
import os
from pathlib import Path
import pty
import select
import struct
import subprocess
import tempfile
import termios
import time

vim = os.environ.get('RV_REGEX_VIM', 'vim')
vim_version = subprocess.check_output([vim, '--version'], text=True)
assert vim_version.startswith('VIM - Vi IMproved 8.2 ')
cases = []
def add(keys, text='foo xx foo\nlast old', **options):
    cases.append({'text': text, 'keys': keys, 'incsearch': True, 'hlsearch': True, **options})
for incsearch in [True, False]:
    for hlsearch in [True, False]:
        for keys in ['/foo', '?foo', '2/foo', '/missing', '/foo/e', '/foo/s+1', '/foo/+1', '/', '//', '/foo/']:
            add(keys, incsearch=incsearch, hlsearch=hlsearch)
for keys in ['/foo\x7f', '/foo\x7f\x7f\x7f', '/foo\x1b', '/foo\x03', '/foo\r',
             '2/foo\r', '/foo/e\r', 'd/foo', 'd/foo\r', 'c/foo', 'y/foo', 'v/foo', 'V/foo',
             '/foo/;/old', '/foo/;/old\r', '/foo/;?foo', '/foo/;?foo\r',
             '/foo\\|', '/foo\\|/e', '/\\vfoo|', '/foo\\|\\c', '/\\m', '/\\c',
             '/\\(', '/foo[', '/[of]', '/f.*o', '/f.\\{-}o', '/foo/unknown',
             '/foo/e+1', '/foo/s-1', '/foo/-1', '/foo/;/missing']:
    add(keys)
for keys in ['/$', '/^', '/\\n', '/a\\nb', '/a\\n\\zsb', '/b\\zs', '/b\\ze', '/b/;/c']:
    add(keys, text='a\nb\nc')
for keys in ['/日本', '?日本', '/日本/e', '/日\\zs本', '/\\t', '/$']:
    add(keys, text='日本 x 日本\n日\t本 old')
for ignore, smart in [(False, False), (True, False), (True, True)]:
    for pattern in ['foo', 'Foo', r'FOO\c', r'foo\C']:
        add('/'+pattern, text='FOO Foo foo old', ignorecase=ignore, smartcase=smart)
for keys in ['?old', '/foo', '2/foo', '/foo/e']:
    add(keys, wrapscan=False)
for keys in [r'/\Mfoo\|', r'/\Vfoo\|', r'/[\v]\|', r'/foo\|\M', r'/foo\|/e\v|',
             r'/foo/e;/', r'/foo/e+1;/', r'/foo/s+1;/', r'/foo/;/',
             r'v/\%V.', r'v/\%Vfoo', r'vl/\%V.', 'v/foo\x1b', 'v/foo\r',
             '/foo\x7f\x7f\x7f\x7f', '/missing\x7f\x7f\x7f\x7f\x7f\x7f\x7ffoo']:
    add(keys)

# Keep every original state, and include Native literal byte ends.
for text, pattern in [('ẞ ẞ', 'ß'), ('S\nS', 'ſ'), ('k\nk', 'K'), ('ẞ́ ẞ́', 'ß')]:
    for suffix in ['', '\r', '\x1b', '\x03', '/e', '/e\r']:
        add('/' + pattern + r'\c' + suffix, text=text)

native = []
with tempfile.TemporaryDirectory(prefix='rust-vim-incsearch-') as directory:
    root = Path(directory)
    (root / 'case.json').write_text('{}')
    script = r'''
set encoding=utf-8 noincsearch hlsearch nowrap nofoldenable nolist
set scrolloff=0 sidescrolloff=0
set ttimeout ttimeoutlen=10
highlight Search cterm=NONE ctermfg=0 ctermbg=11
highlight IncSearch cterm=NONE ctermfg=15 ctermbg=9
highlight Visual cterm=NONE ctermfg=15 ctermbg=12
call setline(1,'aa bb')
let @/='aa'
redraw!
let search_attr=screenattr(1,1)
match IncSearch /bb/
redraw!
let inc_attr=screenattr(1,4)
match Visual /bb/
redraw!
let visual_attr=screenattr(1,4)
match none
let c=json_decode(join(readfile('case.json'),"\n"))
silent %delete _
call setline(1,split(c.text,"\n",1))
let &incsearch=c.incsearch
let &hlsearch=c.hlsearch
let &ignorecase=get(c,'ignorecase',0)
let &smartcase=get(c,'smartcase',0)
let &wrapscan=get(c,'wrapscan',1)
let @/=get(c,'saved','old')
call cursor(1,1)
normal! zt
redraw!
function! Snapshot(timer)
  let painted=[]
  let offset=0
  for row in range(1,line('$'))
    let content=getline(row)
    let byte=0
    for character in split(content,'\zs')+['']
      let column=strdisplaywidth(strpart(content,0,byte))+1
      let attr=screenattr(row,column)
      let style=attr==g:search_attr ? 's' : attr==g:inc_attr ? 'i' : attr==g:visual_attr ? 'v' : attr==0 ? '' : string(attr)
      if !empty(style)
        for at in range(offset+byte,offset+byte+max([1,strlen(character)])-1)
          call add(painted,[at,style])
        endfor
      endif
      let byte+=strlen(character)
    endfor
    let offset+=strlen(content)+1
  endfor
  call writefile([json_encode({'cursor':getpos('.')[1:2],'pattern':@/,'command':getcmdline(),'painted':painted,'text':join(getline(1,'$'),"\n")})],'state.json')
  qa!
endfunction
function! ArmSnapshot(timer)
  if filereadable('keys-sent')
    call timer_stop(a:timer)
    call timer_start(250,function('Snapshot'))
  endif
endfunction
call timer_start(10,function('ArmSnapshot'),{'repeat':-1})
call writefile(['ready'],'ready')
'''
    (root / 'probe.vim').write_text(script)
    for index, case in enumerate(cases):
        (root / 'case.json').write_text(json.dumps(case, ensure_ascii=False))
        for file in ['ready', 'keys-sent', 'state.json']:
            (root / file).unlink(missing_ok=True)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        process = subprocess.Popen([vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-S', 'probe.vim'],
                                   cwd=root, stdin=slave, stdout=slave, stderr=slave,
                                   env={**os.environ, 'TERM': 'xterm-256color'})
        def wait_file(path):
            deadline = time.monotonic() + 10
            while not path.exists() or not path.read_bytes().endswith(b'\n'):
                assert process.poll() is None and time.monotonic() < deadline, (index, case)
                if select.select([master], [], [], .01)[0]:
                    try:
                        os.read(master, 65536)
                    except OSError as error:
                        if error.errno != errno.EIO:
                            raise
        try:
            wait_file(root / 'ready')
            os.write(master, case['keys'].encode())
            (root / 'keys-sent').touch()
            wait_file(root / 'state.json')
            native.append(json.loads((root / 'state.json').read_text()))
            Path('target/incsearch-native-observed.json').write_text(json.dumps({'cases': cases[:len(native)], 'vim': native}, ensure_ascii=False, indent=2))
            deadline = time.monotonic() + 5
            while process.poll() is None:
                assert time.monotonic() < deadline, (index, case, 'native exit timed out')
                if select.select([master], [], [], .01)[0]:
                    try:
                        os.read(master, 65536)
                    except OSError as error:
                        if error.errno != errno.EIO:
                            raise
            assert process.returncode == 0, (index, case, process.returncode)
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)
        if (index + 1) % 20 == 0:
            print(f'Native incsearch observed {index+1}/{len(cases)}', flush=True)
rust = json.loads(subprocess.check_output(['target/debug/examples/incsearch-driver'], input=json.dumps(cases).encode()))
Path('target/incsearch-differential.json').write_text(json.dumps({'vim_executable': vim, 'vim_version': vim_version, 'cases': cases, 'vim': native, 'rust': rust}, ensure_ascii=False, indent=2))
assert len(native) == len(rust) == len(cases)
for index, (case, expected, actual) in enumerate(zip(cases, native, rust)):
    assert actual == expected, json.dumps({'case': index, 'input': case, 'vim': expected, 'rust': actual}, ensure_ascii=False)
print(f'incsearch: {len(cases)} Native pending/commit/cancel states and screen styles matched')
