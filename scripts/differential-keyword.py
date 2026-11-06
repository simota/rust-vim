#!/usr/bin/env python3
"""iskeywordの構文と全Latin1/Unicode代表の所属・文字種をNativeへ照合。"""
import json
from pathlib import Path
import random
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
values = ['', '@,48-57,_,192-255', '@', '^@', '@-@', '@,^a-z,b', '1-255', '^1-255',
          '0', '256', '1-256', '255-1', '1-0', 'a-z', '^a-z', 'z-a', 'a-', '-', '--/',
          ',', ',,', ',,a', 'a,,', 'a,', '^,', '^', '^^', '^,a', 'a, b', ' a', ' ',
          '\t', 'a,\t', 'a, ', 'a-b-c', '+1', '-1', '01', '000000000000000000001',
          '999999999999999999999999999999', 'é', 'ÿ', 'µ', 'ª', 'º', '日', 'Ā',
          'a,é,192-255,^215,^247', chr(92), chr(92)+',', '44', '44-44', '@,^@,a', 'a,a,^a,a',
          '1-255,^1-255,97', '48-57,^5', '48-57,^53', '@,48-57,_,^_', 'a,  b', '9-a']
for number in range(301):
    values += [str(number), '^'+str(number)]
rng = random.Random(2026110703)
for _ in range(100):
    start, end = rng.randrange(301), rng.randrange(301)
    values.append(f'@,{start}-{end},^a-z,_,97')
codes = list(range(256)) + [0x100, 0x301, 0x37e, 0x2003, 0x3000, 0x3042, 0x30a2,
                                0x4e00, 0x203c, 0x2122, 0x1f600, 0x2fa1f, 0x30000]
fixture = {'values': values, 'codes': codes}
with tempfile.TemporaryDirectory(prefix='rust-vim-keyword-') as directory:
    root = Path(directory)
    (root / 'cases.json').write_text(json.dumps(fixture, ensure_ascii=False))
    (root / 'probe.vim').write_text(r'''
set encoding=utf-8
let input=json_decode(join(readfile('cases.json'),"\n"))
let results=[]
for value in input.values
  set iskeyword&
  let failed=v:false
  try
    let &l:iskeyword=value
  catch
    let failed=v:true
  endtry
  if failed || &l:iskeyword !=# value
    call add(results,{'error':v:true})
    continue
  endif
  let selected=[]
  let classes=[]
  for code in input.codes
    let character=nr2char(code)
    call add(selected,match(character,'\k')==0 ? v:true : v:false)
    call add(classes,charclass(character))
  endfor
  call add(results,{'error':v:false,'selected':selected,'classes':classes})
endfor
call writefile([json_encode(results)],'native.json')
qa!
''')
    subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe.vim'], cwd=root, check=True, timeout=60)
    native = json.loads((root / 'native.json').read_text())
    rust = json.loads(subprocess.check_output(['target/debug/examples/keyword-driver'], input=json.dumps(fixture).encode(), timeout=30))
    Path('target/keyword-differential.json').write_text(json.dumps({'fixture': fixture, 'vim': native, 'rust': rust}, ensure_ascii=False, indent=2))
    assert len(native) == len(rust) == len(values)
    for index, (value, expected, actual) in enumerate(zip(values, native, rust)):
        assert expected == actual, (index, value, expected, actual)
print(f'keyword: {len(values)} lists / {len(codes)} membership and class positions matched Native Vim 8.2')
