#!/usr/bin/env python3
"""非正規UTF-8の全128列の文字境界を、読込通知後のengineで固定Vimへ照合する。"""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

vim = shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
keys = ['l', 'll', 'llh', 'lx', 'lxu', 'lxu\x12', 'lyl', 'lylp', 'ldl', 'lD', 'lvld', 'laX\x1b']
cases = [(b'A' + bytes([first, second]) + suffix + b'B', command)
         for first in [0xc0, 0xc1] for second in range(0x80, 0xc0)
         for suffix in [b'', '\u0301'.encode()] for command in keys]
cases += [(b'x\xc1\xa1y Z', command) for command in ['w', 'wb', 'e', 'dw']]
cases += [(b'A' + bytes([first, second]) + suffix + b'B', command)
          for first in [0xc0, 0xc1] for second in range(0x80, 0xc0)
          for suffix in [b'', '\u0301'.encode()] for command in ['$yl0lp', 'lylpu', 'lylpu\x12']]
cases += [(b'x' * prefix + bytes([first, second]) + suffix + b'B', command)
          for prefix in [509, 1023, 4093] for first in [0xc0, 0xc1] for second in range(0x80, 0xc0)
          for suffix in [b'', '\u0301'.encode()] for command in ['$h', '$hx', '$hxu', '$hylp']]
cases += [(b'a\nb\nc', command) for command in ['2D', '2Du', '2Du\x12']]
cases.append((b'\nabc', 'D'))
with tempfile.TemporaryDirectory(prefix='rust-vim-overlong-motions-') as directory:
    root = Path(directory)
    for index, (source, _) in enumerate(cases):
        (root / str(index)).write_bytes(source)
    inputs = [(list(source), command) for source, command in cases]
    (root / 'inputs.json').write_text(json.dumps(inputs))
    (root / 'probe.vim').write_text(r'''
set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos
function! Bytes(text)
 let result=[]
 if !empty(a:text)
  for at in range(0,strlen(a:text)-1)
   call add(result,char2nr(strpart(a:text,at,1),1))
  endfor
 endif
 return result
endfunction
let inputs=json_decode(join(readfile('inputs.json'),"\n"))
let output=[]
for index in range(0,len(inputs)-1)
 execute 'edit! '.index
 call cursor(1,1)
 call setreg('"','','v')
 execute "normal! 0".inputs[index][1]
 let rows=map(getline(1,'$'),'Bytes(v:val)')
 let body=[]
 for row_index in range(0,len(rows)-1)
  if row_index > 0
   call add(body,10)
  endif
  call extend(body,map(rows[row_index],'v:val == 10 ? 0 : v:val'))
 endfor
 call add(output,{'bytes':body,'cursor':getpos('.')[1:2],'register':Bytes(getreg('"')),'register_type':getregtype('"')})
 bwipeout!
endfor
call writefile([json_encode(output)],'native.json')
qa!
''')
    subprocess.run([vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe.vim'], cwd=root, check=True)
    native = json.loads((root / 'native.json').read_text())
    rust = json.loads(subprocess.check_output(['target/debug/examples/byte-motion-driver', str(root / 'inputs.json')], text=True))
assert len(cases) == len(native) == len(rust) == 6920
observations = [{'case': n, 'input': list(source), 'keys': command, 'native': reference, 'rust': actual}
                for n, ((source, command), reference, actual) in enumerate(zip(cases, native, rust))]
failures = [row for row in observations if row['native'] != row['rust']]
Path('target/overlong-motion-differential.json').write_text(json.dumps({
    'vim_executable': vim, 'vim_version': version, 'observed': len(cases),
    'observations': observations, 'failures': failures}, ensure_ascii=False))
assert not failures, failures[:3]
print(f'Overlong motion: {len(cases)} byte payloads/cursors/registers matched Vim 8.2 (engine after load; codec excluded)')
