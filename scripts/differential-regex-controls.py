#!/usr/bin/env python3
"""Nativeバッファ内NUL/行境界と制御文字を、全captureを復号して照合する。"""
import json
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
cases = []
def add(text, pattern):
    cases.append({'text': text, 'pattern': pattern})
codes = [*range(33), 127]
for prefix, opening, group_open, group_close, star in [
    ('', '[', r'\(', r'\)', '*'), (r'\m', '[', r'\(', r'\)', '*'),
    (r'\M', r'\[', r'\(', r'\)', r'\*'), (r'\v', '[', '(', ')', '*'),
    (r'\V', r'\[', r'\(', r'\)', r'\*'),
]:
    for code in codes:
        char = chr(code)
        patterns = [char, '\\' + char, opening + char + ']', opening + '^' + char + ']',
                    group_open + char + group_close + star]
        for pattern in patterns:
            for text in ['a' + char + 'b', 'x\0y\nz', '\0', '\n', char]:
                add(text, prefix + pattern)
    assertion = '@' if prefix == r'\v' else r'\@'
    for char in ['\0', '\n', '\r', '\t']:
        for pattern in [group_open + char + group_close + r'\1',
                        char + assertion + '=' + char,
                        char + assertion + '<=' + char]:
            for text in ['\0\0', '\r\r', '\t\t', '\n\n']:
                add(text, prefix + pattern)
    for first, last in [(0, 0), (0, 9), (9, 0), (0, 122), (10, 122), (1, 31),
                        (5, 11), (13, 10), (9, 10), (10, 10), (0, 1), (1, 127)]:
        pattern = prefix + opening + chr(first) + '-' + chr(last) + ']'
        for code in codes:
            add(chr(code), pattern)
    for char in ['\0', '\n', '\r']:
        add('\0^ \r^', prefix + char + '^')
        add('\0$x \r$x', prefix + char + '$x')
    for pattern in [opening + r'\n]^', '$' + opening + r'\n]']:
        for text in ['a\n^', '$\nx', 'a\nb']:
            add(text, prefix + pattern)
    for pattern in [r'\n', opening + r'\n]', opening + r'^\n]',
                    r'\r', r'\t', r'\e', r'\b', opening + r'\n-]']:
        for text in ['a\0b\nc', '\0', '\n', '\r\t\x1b\b-']:
            add(text, prefix + pattern)

# Named classes use Vim's internal NL code for buffer NUL. Preserve each
# ASCII class in both polarities, including unions, captures and magic modes.
for prefix, opening, left, right in [
    ('', '[', r'\(', r'\)'), (r'\m', '[', r'\(', r'\)'),
    (r'\M', r'\[', r'\(', r'\)'), (r'\V', r'\[', r'\(', r'\)'),
    (r'\v', '[', '(', ')'),
]:
    for name in ['alnum', 'alpha', 'blank', 'cntrl', 'digit', 'graph',
                 'lower', 'print', 'punct', 'space', 'upper', 'xdigit']:
        for negation in ['', '^']:
            atom = opening + negation + '[:' + name + ':]]'
            for text in ['\0\t a', '\0', '\n', '\0\0', '\r\x0b\x0c', 'a\0\u0301b']:
                add(text, prefix + atom)
            add('\0\0', prefix + left + atom + right + r'\1')
            add('\0a', prefix + opening + negation + '[:' + name + ':]a]')

# Builtin range recognition promotes raw NL before general collection parsing.
for prefix, opening in [('', '['), (r'\m', '['), (r'\M', r'\['),
                        (r'\V', r'\['), (r'\v', '[')]:
    for body in ['0-9', '0-7', '0-9a-fA-F', '0-9A-Za-z_', 'A-Za-z_', 'A-Za-z',
                 'a-z', 'A-Z', 'a-b', '0-9a', '0-90-9', '0-9́']:
        for nl in ['\n', '\0', r'\n']:
            for negation in ['', '^']:
                for members in [body + nl, nl + body]:
                    for text in ['\0', '\n', '1\nx', 'x\0y\nz', 'A\0b\n', '\0\n']:
                        add(text, prefix + opening + negation + members + ']')

with tempfile.TemporaryDirectory(prefix='rust-vim-regex-controls-') as directory:
    root = Path(directory)
    # Vim strings cannot represent an embedded NUL. Its buffer and command-line
    # input use NL for file NUL; encode that before crossing the JSON boundary.
    # Search from a leading empty sentinel line with no 'c' flag, so even a line
    # break at the real buffer's first byte is included. It is not substituted,
    # and its one-byte offset is removed from the observed position.
    native_inputs = [{'pattern': c['pattern'].replace('\0', '\n'),
                      'lines': [''] + [line.replace('\0', '\n') for line in c['text'].split('\n')]} for c in cases]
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
    Path('target/regex-controls-differential.json').write_text(json.dumps({'cases': cases, 'native_inputs': native_inputs, 'rust_inputs': rust_cases, 'vim_raw': raw, 'vim': native, 'rust': rust}, ensure_ascii=False, indent=2))
    assert len(cases) == len(native) == len(rust)
    for index, (case, expected, actual) in enumerate(zip(cases, native, rust)):
        assert expected == actual, (index, case, expected, actual)
print(f'regex controls: {len(cases)} Native buffer ranges/all captures/errors matched')
