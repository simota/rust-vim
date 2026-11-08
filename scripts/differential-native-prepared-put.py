#!/usr/bin/env python3
"""原byteと合成文字への特殊register putを全128byteで比較する。"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

vim = os.environ.get('RV_REGEX_VIM') or shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Included patches: 1-3995\n' in version
cases=[(b'A'+bytes([value])+b'\xcc\x81B',command,register) for value in [0x80,0xbf,0xc0,0xdf,0xe0,0xf5,0xfd,0xff] for register in [b'\x81',b'\xc0\x80',b'\xc1\x80',b'\xe0\x81\x80',b'\xcc\x81',b'Q','日'.encode(),b'A\nB'] for command in ['$h"aP','$h"ap','$h"aPu','$h"aPu\x12']]
assert len(cases)==256
cases += [(b'A'+bytes([value])+b'\xcc\x81B',command,register) for value in range(128,256) for register in [b'\x81',b'\xc0\x80',b'\xc1\x80',b'\xe0\x81\x80',b'\xcc\x81',b'Q','日'.encode(),b'A\nB'] for command in ['$h"aP','$h"ap','$h"aPu','$h"aPu\x12']]
with tempfile.TemporaryDirectory(prefix='rust-vim-native-utf8-motions-') as directory:
    root = Path(directory)
    for index, (source, _, register) in enumerate(cases):
        (root / str(index)).write_bytes(source)
        (root / ('reg'+str(index))).write_bytes(register)
    inputs = [(list(source), command, list(register)) for source, command, register in cases]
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
 enew!
 let saved_ul=&l:ul
 setlocal ul=-1
 call setline(1,readfile(string(index),'b'))
 let &l:ul=saved_ul
 call setreg('a',join(readfile('reg'.index,'b'),"\n"),'v')
 call cursor(1,1)
 call setreg('"','','v')
 call feedkeys('0'.inputs[index][1],'xt')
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
assert len(cases) == len(native) == len(rust) == 4352
observations = [{'case': n, 'input': list(source), 'keys': command, 'prepared':list(register), 'native': reference, 'rust': actual}
                for n, ((source, command, register), reference, actual) in enumerate(zip(cases, native, rust))]
failures = [row for row in observations if row['native'] != row['rust']]
Path('target/native-prepared-put-differential.json').write_text(json.dumps({
    'vim_executable': vim, 'vim_version': version, 'observed': len(cases),
    'observations': observations, 'failures': failures}, ensure_ascii=False))
assert not failures, failures[:3]
print(f'Native UTF8 motion: {len(cases)} byte payloads/cursors/registers matched Vim 8.2 (engine after load; codec excluded)')
