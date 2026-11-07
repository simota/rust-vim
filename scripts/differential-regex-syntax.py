#!/usr/bin/env python3
"""対応構文はNativeの範囲/全capture、未対応構文は明示的な拒否を検証する。"""
import json
import os
from pathlib import Path
import string
import subprocess
import tempfile

vim = os.environ.get('RV_REGEX_VIM', 'vim')
vim_version = subprocess.check_output([vim, '--version'], text=True)
assert vim_version.startswith('VIM - Vi IMproved 8.2 ')
cases = []
def add(text, pattern, rejected=False, string_oracle=False):
    cases.append({'text': text, 'pattern': pattern, 'rejected': rejected, 'string_oracle': string_oracle})

modes = [('', '[', r'\%', r'\&', '~'), (r'\m', '[', r'\%', r'\&', '~'),
         (r'\M', r'\[', r'\%', r'\&', r'\~'), (r'\v', '[', '%', '&', '~'),
         (r'\V', r'\[', r'\%', r'\&', r'\~')]
for prefix, opening, percent, conjunction, tilde in modes:
    for suffix in ['^', '$', '#', "'a", '1l', '<2c', '>3v', 'd65', 'o101', 'x41', 'u0041', 'U00000041', 'C', '[abc]', '#=1']:
        add('A abc', prefix + percent + suffix, True)
    for atom in [r'\i', r'\I', r'\k', r'\K', r'\f', r'\F', r'\p', r'\P', r'\Z', r'\_i', r'\_k', r'\_p', r'\_f', r'\z1', r'\z9']:
        add('A abc', prefix + atom, True)
    add('abc', prefix + 'a' + conjunction + 'ab', True)
    add('abc', prefix + tilde, True)
    assertion = '@' if prefix == r'\v' else r'\@'
    for suffix in ['>', '1<=', '42<!']:
        add('abc', prefix + 'a' + assertion + suffix, True)
    for collection in [r'\d65', r'\o101', r'\x41', r'\u0041', r'\U00000041',
                       '[=a=]', '[.a.]', 'x[=é=]y', '[:ident:]', '[:keyword:]',
                       '[:fname:]', '[:tab:]', '[:escape:]', '[:return:]', '[:backspace:]', r'a-\n', r'\n-z']:
        add('A aé\nabc', prefix + opening + collection + ']', True)
    # All ASCII escape spellings, except intentionally rejected numeric atoms.
    for char in string.ascii_letters + string.digits + string.punctuation + '日é':
        if char in 'doxuU':
            continue
        pattern = prefix + opening + '\\' + char + ']'
        for text in ['\\' + char, char, '!\\']:
            add(text, pattern)
    for collection in [r'\n', r'x\n', r'^\n', r'^a\n', r'\n-', r'-\n', r'\n\-a', 'a-z', r'a\-z', r'\t-z', '[:digit:]', '[:alpha:]', '[=ab=]', '[.ab.]']:
        add('a\nb\n-\\x\tAé', prefix + opening + collection + ']')
    for suffix in ['a', r'\q', r'\x41', '[=a=]', '[:digit:]']:
        add('[a[\\x4141q', prefix + opening + suffix, string_oracle=True)
    # Unknown escapes outside collections quote the next character.
    for char in '0gjqTyY日é':
        add('\\' + char, prefix + '\\' + char)
        add(char * 2, prefix + '\\' + char)

for prefix, opening, _, _, _ in modes:
    brace = '{' if prefix == r'\v' else r'\{'
    plus = '+' if prefix == r'\v' else r'\+'
    for bounds in ['+1}', '-+1}', '1,+2}', '+1,2}']:
        add('aa', prefix + 'a' + brace + bounds, True)
    for pattern in [r'\Va\^b', r'\Va\$b']:
        add('a^b a$b', prefix + pattern)
    for character in ['é', '日', '😀']:
        for text in [character, character * 2, character * 4]:
            add(text, prefix + '\\' + character + plus)
    for collection in ['a-[:digit:]', '[:digit:]-a', 'a-[:lower:]', '[:lower:]-z']:
        for text in ['a', '5', '-', 'z', 'a]', '5]', '-]', 'z]']:
            add(text, prefix + opening + collection + ']')

# Append audit witnesses without changing the original 2,045 inputs.
for prefix, _, percent, _, _ in modes:
    for suffix in ['.l', '<.l', '>.l', '.c', '<.c', '>.c', '.v', '<.v', '>.v', "<'a", ">'a"]:
        add('A abc', prefix + percent + suffix, True)
    for atom in [r'\_I', r'\_K', r'\_F', r'\_P', r'\z(']:
        add('A abc', prefix + atom, True)
    assertion = '@' if prefix == r'\v' else r'\@'
    for suffix in ['0<=', '0001<=', '0<!', '0001<!']:
        add('abc', prefix + 'a' + assertion + suffix, True)

with tempfile.TemporaryDirectory(prefix='rust-vim-regex-syntax-') as directory:
    root = Path(directory)
    assert all('\x01' not in c['pattern'] for c in cases)
    (root / 'cases.json').write_text(json.dumps([{**c, 'lines': c['text'].split('\n')} for c in cases], ensure_ascii=False))
    (root / 'probe.vim').write_text(r'''
set encoding=utf-8
let cases=json_decode(join(readfile('cases.json'),"\n"))
let results=[]
function! Observe()
  if empty(g:groups)
    let g:groups=map(range(0,9),'submatch(v:val)')
  endif
  return submatch(0)
endfunction
for c in cases
  silent %delete _
  call setline(1,c.lines)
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
    if c.string_oracle
      let m=matchstrpos(c.text,c.pattern)
      if m[1]!=byte
        cquit 2
      endif
      call add(results,{'error':v:false,'match':m,'groups':matchlist(c.text,c.pattern)})
      continue
    endif
    let delimiter=nr2char(1)
    silent! execute '%s' . delimiter . c.pattern . delimiter . '\=Observe()' . delimiter . 'ge'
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
    subprocess.run([vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe.vim'], cwd=root, check=True, timeout=60)
    native = json.loads((root / 'native.json').read_text())
    # Native buffers expose a virtual LF after the final line. Supply that LF
    # explicitly to the raw-Snapshot regex driver, retaining all byte positions.
    rust_cases = [{**c, 'text': c['text'] + '\n'} for c in cases]
    rust = json.loads(subprocess.check_output(['target/debug/examples/regex-driver'], input=json.dumps(rust_cases).encode(), timeout=60))
    Path('target/regex-syntax-differential.json').write_text(json.dumps({'vim_version': vim_version, 'vim_executable': vim, 'cases': cases, 'rust_inputs': rust_cases, 'vim': native, 'rust': rust}, ensure_ascii=False, indent=2))
    assert len(cases) == len(native) == len(rust)
    rejection_native_errors = sum(c['rejected'] and n['error'] for c, n in zip(cases, native))
    for index, (case, expected, actual) in enumerate(zip(cases, native, rust)):
        if case['rejected']:
            assert actual == {'error': True}, (index, case, expected, actual)
        else:
            assert expected == actual, (index, case, expected, actual)
print(f'regex syntax: {len(cases)} cases, {sum(c["rejected"] for c in cases)} explicit rejections; supported ranges/all captures matched Native')
print(f'Of the explicit rejections: {rejection_native_errors} Native errors; the rest are unsupported Native syntax, not differential matches')
