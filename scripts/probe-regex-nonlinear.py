#!/usr/bin/env python3
"""結合文字と非線形の共有ステップに残る反例をNativeで再現する。"""
import json
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
cases = []
for text in ['a\u0301a\u0301', 'a\u0301b', 'a\u0301', 'a\u0301a\u0301b', 'aa']:
    for pattern in [r'\(a\|.\)\1', r'\(a\|.\)\@=.', r'a\|.\@=.', r'\(a\|.\)b', r'\(.\|a\)\1', r'\(a\|.\)\@!.']:
        cases.append({'text': text, 'pattern': pattern})

with tempfile.TemporaryDirectory(prefix='rust-vim-regex-controls-') as directory:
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
    rust = json.loads(subprocess.check_output(['target/debug/examples/regex-driver'], input=json.dumps(rust_cases).encode(), timeout=60))
    Path('target/regex-nonlinear-probe.json').write_text(json.dumps({'cases': cases, 'native_inputs': native_inputs, 'rust_inputs': rust_cases, 'vim_raw': raw, 'vim': native, 'rust': rust}, ensure_ascii=False, indent=2))
    assert len(cases) == len(native) == len(rust)
    for index, (case, expected, actual) in enumerate(zip(cases, native, rust)):
        assert expected == actual, (index, case, expected, actual)
print(f'regex composing: {len(cases)} Native buffer ranges/all captures/errors matched')
