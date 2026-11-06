#!/usr/bin/env python3
"""Vim 8.2の実画面と全文走査の強調バイト位置を照合する。"""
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

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
cases = []
def add(text, pattern, **options):
    cases.append({'text': text, 'pattern': pattern, 'highlights': True, **options})

for text, pattern in [
    ('foo xx foo', 'foo'), ('aaaaa', 'aa'), ('aaaaa', r'a\+'),
    ('aaaa', r'a\zea'), ('aaaaa', r'a\zsa'), ('abc abc', r'a\zsb\zec'),
    ('foo bar foo', r'\<foo\>'), ('foo_ foo', r'foo\>'),
    ('aéa', r'a\@='), ('aéa', r'é\@='), ('aéa', r'é\@!'),
    ('a\nb a\nb', r'a\nb'), ('ab\n日', '^'), ('ab\n日', '$'),
    ('', '^'), ('', '$'), ('a', r'a\zs'), ('é', r'é\zs'),
    ('ab\n\n日', '$'), ('ab\n\n日', '^'), ('ab\n\n日', r'\n'),
    ('', r'\n'), ('a', r'a\n'), ('a', r'\n$'), ('a', '^$'), ('a', r'\n\zs'),
    ('a\nb\nc', r'a\_.*c'), ('a\nb\nc', r'a\n\zsb'),
    ('a\nb\nc', r'a\zsa\|b'), ('a\nb\nc', r'a\zsb\|c'),
    ('ab ab', r'\(ab\)\1'), ('abab ab', r'\(ab\)\1'),
    ('aabaa aabaa', r'\(a\+\)b\1'), ('abc abc', r'a\(bc\)\@='),
    ('abc abc', r'\(ab\)\@<=c'), ('foo foox', r'foo\(x\)\@!'),
    ('日本 日本語', '日本'), ('日本 日本語', r'\<日本\>'),
    ('éé é', r'é\+'), ('a\t日', r'\t'), ('a\t日', r'a\t日'),
    ('a\t日', '.'), ('a\t日', r'\s'), ('a\tb\na\tc', '$'),
    ('aaaa', r'a\{-}'), ('baaac', r'a\{-1,2}'),
    ('x\ny', r'\_^'), ('x\ny', r'\_$'), ('a\nb\na', r'a\|b'),
    ('a\nb\na', r'^a$'), ('a\nb', r'a\n\zsb\zs'),
]:
    add(text, pattern)
for ignore, smart in [(False, False), (True, False), (True, True)]:
    for pattern in ['foo', 'Foo', r'FOO\c', r'foo\C', '[a-z]', r'\l']:
        add('FOO Foo foo', pattern, ignore_case=ignore, smart_case=smart)
for pattern in [r'\%V.', r'\%Vbcd', r'bcd\%V', r'\%Vbc\%V', r'\%Vb\|bc']:
    add('abcde', pattern, visual=[1, 3])
for pattern in [r'\%V日', r'日本\%V', r'\%V本', r'語\%V']:
    add('日本語', pattern, visual=[0, 3])
add('a\nbc\nd', r'\%V.', visual=[2, 5])

with tempfile.TemporaryDirectory(prefix='rust-vim-highlights-') as directory:
    root = Path(directory)
    (root / 'cases').write_text(json.dumps(cases, ensure_ascii=False))
    script = r'''
set encoding=utf-8 hlsearch noincsearch nowrap nofoldenable nolist
set scrolloff=0 sidescrolloff=0
let cases=json_decode(join(readfile('cases'), "\n"))
let results=[]
for c in cases
  silent %delete _
  call setline(1, split(c.text, "\n", 1))
  let &ignorecase=get(c,'ignore_case',0)
  let &smartcase=get(c,'smart_case',0)
  if has_key(c,'visual')
    let first=byte2line(c.visual[0]+1)
    let last=byte2line(c.visual[1]+1)
    call cursor(first,c.visual[0]-line2byte(first)+2)
    normal! v
    call cursor(last,c.visual[1]-line2byte(last)+2)
    execute "normal! \<Esc>"
  endif
  let @/=c.pattern
  call cursor(1,1)
  normal! zt
  redraw!
  let painted=[]
  let offset=0
  for row in range(1,line('$'))
    let content=getline(row)
    let byte=0
    for character in split(content,'\zs')
      let column=strdisplaywidth(strpart(content,0,byte))+1
      if screenattr(row,column)!=0
        call extend(painted,range(offset+byte,offset+byte+strlen(character)-1))
      endif
      let byte+=strlen(character)
    endfor
    if screenattr(row,strdisplaywidth(content)+1)!=0
      call add(painted,offset+strlen(content))
    endif
    let offset+=strlen(content)+1
  endfor
  call add(results,{'error':v:false,'painted':painted})
endfor
call writefile([json_encode(results)],'native.json')
qa!
'''
    (root / 'probe.vim').write_text(script)
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
    process = subprocess.Popen(
        ['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-S', 'probe.vim'],
        cwd=root, stdin=slave, stdout=slave, stderr=slave,
        env={**os.environ, 'TERM': 'xterm-256color'})
    terminal = bytearray()
    try:
        deadline = time.monotonic() + 30
        while process.poll() is None:
            assert time.monotonic() < deadline, 'Vim screen probe timed out'
            if select.select([master], [], [], .01)[0]:
                try:
                    terminal.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO:
                        raise
        assert process.returncode == 0, (process.returncode, terminal.decode(errors='replace'))
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        os.close(master)
        os.close(slave)
    native = json.loads((root / 'native.json').read_text())
    rust = json.loads(subprocess.check_output(
        ['target/debug/examples/regex-driver'], input=json.dumps(cases).encode()))
    assert len(native) == len(rust) == len(cases)
    for index, (case, expected, actual) in enumerate(zip(cases, native, rust)):
        assert actual == expected, json.dumps(
            {'case': index, 'input': case, 'vim': expected, 'rust': actual}, ensure_ascii=False)
print(f'highlights: {len(cases)} Native screen byte maps matched')
