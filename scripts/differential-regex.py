#!/usr/bin/env python3
"""Vimパターンを一致範囲・全capture・解析エラーで照合する。"""
import json
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
cases = []
def add(text, pattern, **options):
    cases.append({'text': text, 'pattern': pattern, **options})
for prefix, wildcard, plus, group, alt in [('', '.', r'\+', r'\(ab\)', r'\|'),
                                         (r'\m', '.', r'\+', r'\(ab\)', r'\|'),
                                         (r'\M', r'\.', r'\+', r'\(ab\)', r'\|'),
                                         (r'\v', '.', '+', '(ab)', '|'),
                                         (r'\V', r'\.', r'\+', r'\(ab\)', r'\|')]:
    for text, pattern in [('xabcz', 'ab'), ('aXb', 'a'+wildcard+'b'), ('a.b', 'a'+wildcard+'b'),
                          ('xaaab', 'a'+plus+'b'), ('xabab', group+'*'), ('xcat', 'dog'+alt+'cat')]:
        add(text, prefix+pattern)
for text, pattern in [
    ('abc', '^abc$'), ('xabc', '^abc'), ('abcx', 'abc$'), ('a^b', 'a^b'), ('a$b', 'a$b'),
    ('xxabc','[a-z]'), ('xxABC','[A-Z]'), ('5a','[^0-9]'), ('5a','[[:digit:]]'),
    ('日本éA','[[:alpha:]]'), ('A-a','[-a]'), (']x','[]x]'), ('[x','['), ('[]','[]'),
    ('a12b34b',r'a.\{-}b'), ('aaab',r'a\{-1,3}b'), ('x12345',r'\d\{-}'), ('12345',r'\d\{-2,4}'),
    ('baaac',r'a\{-}'), ('baaaac',r'a\{2,3}'), ('baaaac',r'a\{,2}'), ('baaaac',r'a\{2,}'),
    ('baaaac',r'a\{2}'), ('xyz',r'x\?y'), ('xyz',r'x\=y'),
    ('abcdef',r'ab\zscd'), ('abcdef',r'ab\zecd'), ('abcdef',r'ab\zscd\zeef'),
    ('abcdef',r'\zsabc\ze'), ('abcdef',r'a\zsbc\zsd'), ('abcdef',r'ab\zec\zede'),
    ('abcdef',r'abc\zedef\zs'), ('foobar',r'\(foo\)\zsbar'),
    ('foobar',r'foo\(bar\)\@='), ('foox',r'foo\(bar\)\@!'), ('aaab',r'\(a\+\)\@<=b'),
    ('xb',r'a\@<!b'), ('abc',r'\(ab\)\@<=c'), ('abc',r'a\(bc\)\@='),
    ('xabab',r'\(ab\)\1'), ('aabaa',r'\(a\+\)b\1'), ('abccab',r'\(ab\)\(c\)\2\1'),
    ('日本日本',r'\(日本\)\1'), ('foo foo',r'\(foo\) \1'),
    ('foo bar',r'\<foo\>'), ('xfoo foo',r'\<foo'), ('foobar foo',r'foo\>'),
    ('日本 文',r'\<日本\>'), ('_foo foo_',r'\<foo\>'),
    ('a2',r'\d'), ('A a',r'\l'), ('a A',r'\u'), ('x09ff',r'\x\+'), ('a 7',r'\o'),
    ('a \tX',r'\s\+'), (' a',r'\S'), ('!x',r'\w'), ('5x',r'\h'), ('5x',r'\a'),
    ('abc',r'\%('), ('abc',r'\('), ('abc',r'\)'), ('abc',r'a\+\+'), ('abc',r'\1'),
    ('abc',r'[z-a]'), ('abc',r'a\{4,2}'),
]:
    add(text, pattern)
for text, pattern in [
    ('abc', r'a\@=a'), ('xbc', r'a\@=a'), ('az-', r'[a\-z]'), ('b', r'[a\-z]'), ('aab', r'a\+\@=a'), ('aab', r'\(a\+\)\@=a'),
    ('abc', r'x\@!a'), ('abc', r'a\@!a'), ('xbc', r'a\@!x'), ('日本', r'文\@!日'),
    ('ab', r'a\@<=b'), ('xb', r'a\@<=b'), ('日本', r'日\@<=本'),
    ('ab', r'a\@<!b'), ('xb', r'a\@<!b'), ('日本', r'文\@<!本'), ('ab', r'x\@<!a'),
    ('foo_ foo', r'foo\>'), ('a foo b', r'\<foo'), ('*a', r'^*a'),
]:
    add(text, pattern)
for ignore, smart in [(False, False), (True, False), (True, True)]:
    for pattern in ['foo', 'Foo', r'FOO\c', r'foo\C', r'\l', r'\u', '[a-z]', '[[:lower:]]', '[^[:lower:]A]', r'\cFoo\C', r'\CFoo\c']:
        add('FOO Foo foo ABCabc', pattern, ignore_case=ignore, smart_case=smart)
for pattern in [r'\%Vbcd',r'bcd\%V',r'\%Vbcd\%V',r'bc\%V',r'cd\%V',r'\%Vbc',r'\%Vb\|bc']:
    add('abcde', pattern, visual=[1, 3])
for pattern in [r'\%V日本語', r'日本\%V', r'日\%V', r'\%V本', r'語\%V']:
    add('日本語', pattern, visual=[0, 3])
add('a'*4000+'日本xyz', '日本x', start=3999)
with tempfile.TemporaryDirectory(prefix='rust-vim-regex-') as directory:
    root = Path(directory)
    (root / 'cases').write_text(json.dumps(cases, ensure_ascii=False))
    script = r'''
let cases=json_decode(join(readfile('cases'), "\n"))
let results=[]
for c in cases
  let &ignorecase=get(c,'ignore_case',0)
  let &smartcase=get(c,'smart_case',0)
  let v:errmsg=''
  let m=[]
  let groups=[]
  if has_key(c,'visual') || get(c,'smart_case',0)
    call setline(1,c.text)
    if has_key(c,'visual')
      call cursor(1,c.visual[0]+1)
      normal! v
      call cursor(1,c.visual[1]+1)
      execute "normal! \<Esc>"
    endif
    call cursor(1,1)
    silent! let s=searchpos(c.pattern,'cnW')
    silent! let e=searchpos(c.pattern,'cneW')
    if s[0]
      let start=s[1]-1
      let finish=e[1]-1+strlen(matchstr(strpart(c.text,e[1]-1),'^.'))
      let value=strpart(c.text,start,finish-start)
      let m=[value,start,finish]
      let groups=[value]+repeat([''],9)
    endif
  else
    silent! let m=matchstrpos(c.text,c.pattern,get(c,'start',0))
    if empty(v:errmsg) && len(m) && m[1]>=0
      let groups=matchlist(c.text,c.pattern,get(c,'start',0))
    endif
  endif
  if !empty(v:errmsg)
    call add(results,{'error':v:true})
  elseif empty(m) || m[1]<0
    call add(results,{'error':v:false,'match':v:null,'groups':[]})
  else
    call add(results,{'error':v:false,'match':m,'groups':groups})
  endif
endfor
call writefile([json_encode(results)],'result')
qa!
'''
    (root / 'script').write_text(script)
    result = subprocess.run(['vim','-Nu','NONE','-N','-n','-i','NONE','-es','-S','script'], cwd=root, timeout=30)
    assert result.returncode == 0, result.returncode
    expected = json.loads((root / 'result').read_text())
    actual = json.loads(subprocess.check_output(['target/debug/examples/regex-driver'], input=json.dumps(cases), text=True, timeout=30))
    failures = [{'case':index,'input':case,'vim':want,'rust':got} for index,(case,want,got) in enumerate(zip(cases,expected,actual)) if want!=got]
    Path('/tmp/rust-vim-regex-differences.json').write_text(json.dumps(failures,ensure_ascii=False,indent=2))
    assert len(actual) == len(expected) == len(cases)
    assert not failures, failures[:3]
print(f'Vim regex: {len(cases)} match/capture/error cases matched Vim 8.2')
