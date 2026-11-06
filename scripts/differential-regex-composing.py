#!/usr/bin/env python3
"""結合列の原子・反復・捕捉・文字種をNativeバッファへ照合する。"""
import json
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
cases = []
for text in ['a\u0301', 'a\u0301\u0323', 'a\u0323\u0301', 'a\u0323', 'A\u0301', '\u0301', '\u0301\u0301', 'a\u0301b']:
    for pattern in ['a', 'a\u0301', '\u0301', '.', '.\u0301', '[a]', r'\a', r'\(.\)', r'\(a\).', r'a\zs.', r'a\ze.', r'\<.\+\>', 'a\u0301*']:
        cases.append({'text': text, 'pattern': pattern})

def add(text, pattern, **options):
    cases.append({'text': text, 'pattern': pattern, **options})
for prefix, dot, opening, left, right, plus, star, alt, assertion in [
    ('', '.', '[', r'\(', r'\)', r'\+', '*', r'\|', r'\@'),
    (r'\m', '.', '[', r'\(', r'\)', r'\+', '*', r'\|', r'\@'),
    (r'\M', r'\.', r'\[', r'\(', r'\)', r'\+', r'\*', r'\|', r'\@'),
    (r'\v', '.', '[', '(', ')', '+', '*', '|', '@'),
    (r'\V', r'\.', r'\[', r'\(', r'\)', r'\+', r'\*', r'\|', r'\@'),
]:
    patterns = ['a', 'a\u0301', 'a\u0301\u0323', '\u0301', dot, dot + '\u0301',
                dot + dot, dot + star, opening + 'a]', opening + '^b]', opening + '\u0301]',
                r'\a', left + dot + right, left + 'a' + right + dot,
                left + dot + right + r'\1', 'a' + assertion + '=' + dot,
                'a' + assertion + '!' + dot, 'a' + assertion + '<=' + dot,
                dot + assertion + '<=' + 'b', 'a' + alt + dot,
                'a\u0301' + plus, left + 'a\u0301' + right + star,
                r'\<' + dot + plus + r'\>', r'a\zs' + dot, r'a\ze' + dot,
                opening + 'a]\u0301', '^\u0301', '$\u0301', r'\é', r'\é' + plus]
    texts = ['a\u0301', 'a\u0323\u0301', 'a\u0301b', 'a\u0301a\u0301',
             '\u0301', '\u0301\u0301', 'a\n\u0301b', 'A\u0301', 'a\u0345b',
             '😀\ufe0fb', 'é\u0301é', '^\u0301', '$\u0301', 'a\u0301b\u0301',
             'a' + '\u0301' * 40, 'لام', 'لأ', 'ل\u0651ا', '\0\u0301b']
    for text in texts:
        for pattern in patterns:
            add(text, prefix + pattern)
    for ignore, smart in [(False, False), (True, False), (True, True)]:
        for pattern in ['a\u0301', 'A\u0301', 'a\u0345', dot, r'\a', opening + 'a]']:
            add('A\u0301 a\u0301 A\u0345 a\u0345', prefix + pattern, ignore_case=ignore, smart_case=smart)
    for keyword in ['@,48-57,_,192-255', '@,45', '35']:
        add('a\u0301 漢\u0301か', prefix + r'\<' + dot + plus + r'\>', keyword=keyword)
for pattern in [r'\<.\+\>\nb', r'.\_.*b', r'.\n.', r'[a]\nb']:
    add('a\u0301\nb', pattern)
for count in [5, 6, 7, 12, 40]:
    marks = ''.join(chr(0x300 + index) for index in range(count))
    for pattern in ['a' + marks, marks, '.', 'a' + marks[-1]]:
        add('a' + marks, pattern)

for text in ['لام', 'لأ', 'a\u0301', 'A\u0301', 'a\u0301b', 'ς\u0301', 'Σ\u0301']:
    for pattern in ['ا', '[ا]', 'أ', '[أ]', r'a\|.\|', r'.\|\(\)\|a', r'a\|a.', r'\(a\|.\)b', r'a\|[a]', 'Σ'+r'\|.\c', 'ς'+r'\|.\c']:
        cases.append({'text': text, 'pattern': pattern})

for prefix, opening in [('', '['), (r'\m', '['), (r'\M', r'\['), (r'\v', '['), (r'\V', r'\[')]:
    for text in ['a\u0301b\u0301', '\u0301\u0301', 'a\u0301', '\u0301', '\t\u0301\u0301']:
        for pattern in ['\\\u0301', r'\t' + '\u0301', opening + r'\n' + '\u0301]']:
            add(text, prefix + pattern)

for text in ['لا', 'ل\u0651ا', 'لا\u0651', 'لام']:
    for pattern in ['لا' + r'\@=', r'\<لا\>', r'\(لا\)\1']:
        add(text, pattern, keyword='@,45')

# Literal leading stars retain composing marks; explicitly active quoted stars
# still require an operand and may repeat an anchor.
for prefix in ['', r'\m', r'\M', r'\V', r'\v']:
    for star in ['*\u0301', '\\*\u0301']:
        for body in [star, '^' + star, r'\(' + star + r'\)', star + '*', 'a' + r'\|' + star]:
            for text in ['*\u0301', '*\u0301*\u0301', '*\u0301\u0301b', 'a\u0301', '^a\u0301']:
                add(text, prefix + body)


for prefix, dot, opening, left, right, alt, bounds, assertion in [
    ('', '.', '[', r'\(', r'\)', r'\|', r'\{', r'\@'),
    (r'\m', '.', '[', r'\(', r'\)', r'\|', r'\{', r'\@'),
    (r'\M', r'\.', r'\[', r'\(', r'\)', r'\|', r'\{', r'\@'),
    (r'\V', r'\.', r'\[', r'\(', r'\)', r'\|', r'\{', r'\@'),
    (r'\v', '.', '[', '(', ')', '|', '{', '@'),
]:
    patterns = [left + dot + alt + 'a' + right + dot + dot,
                left + 'a' + alt + dot + right + dot + dot,
                left + opening + 'a]' + alt + 'a' + right + dot + dot,
                left + dot + alt + 'a' + right + dot + assertion + '=' + dot + dot,
                left + 'a\u0301' + alt + 'a' + right + dot,
                left + 'a' + alt + 'a\u0301' + right + dot,
                left + dot + alt + 'ل' + right + dot,
                left + dot + alt + 'Σ' + right + dot + dot + r'\c',
                dot + bounds + '0}', dot + bounds + '2}', dot + bounds + '2,3}',
                dot + bounds + '2,0}', left + dot + bounds + '2}' + right,
                left + dot + bounds + '0,2}' + right, left + dot + right + bounds + '2,3}',
                left + 'a\u0301' + right + bounds + '2}']
    for text in ['a\u0301bc', 'a\u0301a\u0301b', 'A\u0301bc', 'لاbc', 'لأbc', 'Σ\u0301bc', 'a\u0301', 'abc']:
        for pattern in patterns:
            add(text, prefix + pattern)
    for text, body in [('*a\u0301', '*' + dot + '\u0301'),
                       ('*\u0301', '*\\\u0301' + alt + dot),
                       ('a^b\u0301', 'a^' + dot + '\u0301'),
                       ('a$b\u0301', 'a$' + dot + '\u0301')]:
        add(text, prefix + body)
    add('*\u0301', prefix + left + '*\u0301' + right)
for text in ['a\nb', 'a\n\u0301b', 'a\u0301\nb', 'a\u0301\nb\u0301']:
    for pattern in [r'\(\_.\{3}\)', r'\(a\n.\)', r'\(a[\n].\)', r'\(\_.\)\{2,3}']:
        add(text, pattern)

with tempfile.TemporaryDirectory(prefix='rust-vim-regex-composing-') as directory:
    root = Path(directory)
    # Vim strings cannot represent an embedded NUL. Its buffer and command-line
    # input use NL for file NUL; encode that before crossing the JSON boundary.
    native_inputs = [{'pattern': c['pattern'].replace('\0', '\n'),
                      'lines': [''] + [line.replace('\0', '\n') for line in c['text'].split('\n')], 'ignore_case': c.get('ignore_case', False), 'smart_case': c.get('smart_case', False), 'keyword': c.get('keyword','@,48-57,_,192-255')} for c in cases]
    (root / 'cases.json').write_text(json.dumps(native_inputs, ensure_ascii=False))
    (root / 'probe.vim').write_text(r'''
set encoding=utf-8
let cases=json_decode(join(readfile('cases.json'),"\n"))
let results=[]
function! Observe()
  if empty(g:groups)
    let g:groups=map(range(0,9),'submatch(v:val,1)')
  endif
  return submatch(0)
endfunction
for c in cases
  silent %delete _
  call setline(1,c.lines)
  call cursor(1,1)
  let &ignorecase=c.ignore_case
  let &smartcase=c.smart_case
  let &l:iskeyword=c.keyword
  let @/=c.pattern
  let v:errmsg=''
  let groups=[]
  silent! let start=searchpos(c.pattern,'nW')
  if !empty(v:errmsg)
    call add(results,{'error':v:true})
  elseif start[0]==0
    call add(results,{'error':v:false,'start':v:null,'lines':[]})
  else
    if start[0]<2
      cquit 2
    endif
    let byte=line2byte(start[0])+start[1]-3
    " Reuse @/ so a raw LF in the pattern cannot split this Ex command.
    silent! 2,$s##\=Observe()#ge
    if !empty(v:errmsg) || empty(groups)
      call add(results,{'error':v:true})
    else
      call add(results,{'error':v:false,'start':byte,'lines':groups})
    endif
  endif
endfor
call writefile([json_encode(results)],'native.json')
qa!
''')
    subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe.vim'], cwd=root, check=True, timeout=60)
    raw = json.loads((root / 'native.json').read_text())
    native = []
    for value in raw:
        if value['error']:
            native.append({'error': True})
        elif value['start'] is None:
            native.append({'error': False, 'match': None, 'groups': []})
        else:
            # Each submatch(,1) element is one buffer line: embedded NL is file
            # NUL, while the boundaries between elements are actual line breaks.
            groups = ['\n'.join(line.replace('\n', '\0') for line in group) for group in value['lines']]
            start = value['start']
            native.append({'error': False, 'match': [groups[0], start, start + len(groups[0].encode())], 'groups': groups})
    rust_cases = [{**c, 'text': c['text'] + '\n'} for c in cases]
    rust = []
    for begin in range(0, len(rust_cases), 150):
        rust.extend(json.loads(subprocess.check_output(['target/debug/examples/regex-driver'], input=json.dumps(rust_cases[begin:begin + 150]).encode(), timeout=60)))
    Path('target/regex-composing-differential.json').write_text(json.dumps({'cases': cases, 'native_inputs': native_inputs, 'rust_inputs': rust_cases, 'vim_raw': raw, 'vim': native, 'rust': rust}, ensure_ascii=False, indent=2))
    assert len(cases) == len(native) == len(rust)
    for index, (case, expected, actual) in enumerate(zip(cases, native, rust)):
        assert expected == actual, (index, case, expected, actual)
print(f'regex composing: {len(cases)} Native buffer ranges/all captures/errors matched')
