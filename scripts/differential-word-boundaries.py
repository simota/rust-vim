#!/usr/bin/env python3
"""Vimの文字種とiskeywordを使う単語境界を、範囲と全captureで照合する。"""
import json
from pathlib import Path
import random
import re
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
cases = []
def add(text, pattern, **options):
    cases.append({'text': text, 'pattern': pattern, **options})
for keyword in ['@,48-57,_,192-255', '@', '@,45', '35', '', 'a-z', '1-255', '@,^a-z']:
    for text in ['foo-bar foo', 'foo_bar bar', 'a#b # foo', 'fooªbarºµ', '漢かなカナabc😀def', 'a\nb\na', 'a\u0301 b']:
        for pattern in [r'\<', r'\>', r'\<.\+\>', r'\<foo', r'foo\>', r'\<bar\>', r'\<漢', r'\<かな', r'\<😀\>', r'^\<.*\>$']:
            add(text, pattern, keyword=keyword)
for text, pattern in [
    ('漢かな', r'\<かな'), ('かな漢', r'かな\>'), ('漢カタカナ', r'\<カタカナ'),
    ('a😀b', r'\<😀\>'), ('fooªbar', r'\<bar'), ('fooºbar', r'foo\>'),
    ('ab ab', r'\<a.*b\>'), ('ab ab', r'\<a.\{-}b\>'),
    ('foo_bar!', r'\(\<foo\>\|foo_bar\)\zs!'),
    ('foo_bar!', r'\(\<foo\>\|foo_bar\)\ze!'),
    ('a a', r'\(\<a\)\+'), ('a a', r'\<\(a\|aa\)\>'),
    ('foo foox', r'\<foo\(x\)\@!'), ('foo foo', r'\<\(foo\) \1\>'),
    ('日本日本', r'\<\(日本\)\1\>'), ('漢かな 漢かな', r'\<漢\zsかな\>'),
]:
    add(text, pattern)
for keyword in ['@,48-57,_,192-255', '@,45', 'a-z', '']:
    for text, pattern in [('x漢\nかな!', r'\<漢\nかな\>'), ('foo\nbar!', r'\<foo\nbar\>'),
                          ('x漢\nかな!', r'\<漢\_.*かな\>'), ('a\nb', r'\<a\>\n\<b\>')]:
        add(text, pattern, keyword=keyword)
    for ignore, smart in [(False, False), (True, False), (True, True)]:
        for pattern in [r'\<a\>', r'\<A\>', r'\<a\c', r'\<A\C']:
            add('A a Aa aA', pattern, keyword=keyword, ignore_case=ignore, smart_case=smart)
rng = random.Random(2026110704)
for _ in range(100):
    text = ''.join(rng.choice(['a', 'b', '_', '-', '漢', 'か', 'カ', '😀', ' ', 'ª']) for _ in range(12))
    add(text, rng.choice([r'\<.\+\>', r'\<a.\{-}\>', r'\<\(a\|漢\|😀\)', r'\<.*\ze\>', r'\<.\{1,3}\>']), keyword=rng.choice(['@,48-57,_,192-255', '@,45', '35', 'a-z']))

# Long clusters, leading marks, variation selectors, and empty/nullable priorities.
for keyword in ['@,48-57,_,192-255', '35']:
    for text in ['a' + '\u0301' * 40 + ' b', '\u0301a', '\u0301\u0301 a', 'a\n\u0301b', '😀\ufe0fa', 'a\u0301漢']:
        for pattern in [r'\<', r'\>', r'\<.\+\>', r'\<.\+\>\nb']:
            add(text, pattern, keyword=keyword)
for pattern in [r'\<\(a*\)*b\>', r'\<\(ab\|a\)b\>', r'\<\(a\|ab\)\>', r'\<\(a*\|b\)*\>', r'\<\(a*\)\{0,2}b\>']:
    add('aab ab b', pattern)

# Every composing interval edge and neighbour is checked against Native Vim.
ranges = re.findall(r'\(0x([0-9a-f]+), 0x([0-9a-f]+)\)', Path('crates/rv-core/src/composing.rs').read_text())
assert len(ranges) == 290
for first, last in ranges:
    for code in [int(first, 16) - 1, int(first, 16), int(last, 16), int(last, 16) + 1]:
        add('😀' + chr(code) + 'a', r'\>')
for keyword in ['@,48-57,_,192-255', '@,45']:
    for text in ['a', 'aa', 'aab', 'b', 'ab', 'aaba', 'aab ab b', ' aa!']:
        for pattern in [r'\<\(a*\)*b\>', r'\<\(a*\|b\)*\>', r'\<\(b\|a*\)*\>', r'\<\(\(a*\)*\)*b\>', r'\<\(a*\)*a\>', r'\<\(a*\)*\|b']:
            add(text, pattern, keyword=keyword)

with tempfile.TemporaryDirectory(prefix='rust-vim-word-boundaries-') as directory:
    root = Path(directory)
    (root / 'cases.json').write_text(json.dumps([{**c, 'lines': c['text'].split('\n')} for c in cases], ensure_ascii=False))
    (root / 'probe.vim').write_text(r'''
set encoding=utf-8
let cases=json_decode(join(readfile('cases.json'),"\n"))
let results=[]
function! Observe()
  if empty(g:groups)
    let g:groups=map(range(0,9),'submatch(v:val)')
  endif
  return submatch(0,1)
endfunction
for c in cases
  silent %delete _
  call setline(1,c.lines)
  let &l:iskeyword=get(c,'keyword','@,48-57,_,192-255')
  let &ignorecase=get(c,'ignore_case',0)
  let &smartcase=get(c,'smart_case',0)
  call cursor(1,1)
  let v:errmsg=''
  let groups=[]
  silent! let start=searchpos(c.pattern,'cnW')
  if !empty(v:errmsg)
    call add(results,{'error':v:true})
  elseif start[0]==0
    call add(results,{'error':v:false,'match':v:null,'groups':[]})
  else
    let byte=line2byte(start[0])+start[1]-2
    silent! execute '%s#' . escape(c.pattern,'#') . '#\=Observe()#ge'
    if !empty(v:errmsg) || empty(groups)
      call add(results,{'error':v:true})
    else
      call add(results,{'error':v:false,'match':[groups[0],byte,byte+strlen(groups[0])],'groups':groups})
    endif
  endif
endfor
call writefile([json_encode(results)],'native.json')
qa!
''')
    subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe.vim'], cwd=root, check=True, timeout=60)
    native = json.loads((root / 'native.json').read_text())
    rust = json.loads(subprocess.check_output(['target/debug/examples/regex-driver'], input=json.dumps(cases).encode(), timeout=60))
    Path('target/word-boundaries-differential.json').write_text(json.dumps({'cases': cases, 'vim': native, 'rust': rust}, ensure_ascii=False, indent=2))
    assert len(cases) == len(native) == len(rust)
    for index, (case, expected, actual) in enumerate(zip(cases, native, rust)):
        assert expected == actual, json.dumps({'case': index, 'input': case, 'vim': expected, 'rust': actual}, ensure_ascii=False)
print(f'word boundaries: {len(cases)} Native ranges and all capture values matched')
