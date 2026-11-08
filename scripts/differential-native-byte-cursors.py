#!/usr/bin/env python3
"""不正byte+合成文字のNative cursor/editを全128列で比較する。"""
import hashlib
import os
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

vim = os.environ.get('RV_REGEX_VIM') or shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Included patches: 1-3995\n' in version
keys=['l','ll','llh','$h','$hh','w','wb','e','lyl','lylp','lx','ldl','/.\r',r'/\<.\+'+'\r']
cases=[(b'A'+bytes([value])+b'\xcc\x81B',command) for value in [0x80,0xbf,0xc0,0xdf,0xe0,0xf5,0xfd,0xff] for command in keys]
cases += [(b'A'+bytes([value])+b'\xcc\x81B',command) for value in [0x80,0xbf,0xc0,0xdf,0xe0,0xf5,0xfd,0xff] for command in ['$hx','$hxu','$hxu\x12','$hyl','$hylp','$hiQ\x1b']]
assert len(cases) == 160
cases += [(b'A'+bytes([value])+b'\xcc\x81B', command) for value in range(128,256) for command in ['$hP','$hylP','$hX','$hrQ','$hi\x1b','$hiQ\x1b','$haQ\x1b','$hma','$hvx','$hvy','$hvyp','$hylp','$h2x','$hxu\x12','ll','wb','l2x','lD','lchQ\x1b','lclQ\x1b']]
cases += [(b'A'+bytes([value])+b'\xcc\x81B', command) for value in range(128,256) for command in ['2l','l2l','$2h','$hma0`a','$hvcQ\x1b','$hiQ\x08\x1b','$hylPu','$hylPu\x12']]
with tempfile.TemporaryDirectory(prefix='rust-vim-native-utf8-motions-') as directory:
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
 enew!
 let saved_ul=&l:ul
 setlocal ul=-1
 call setline(1,readfile(string(index),'b'))
 let &l:ul=saved_ul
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
assert len(cases) == len(native) == len(rust) == 3744
observations = [{'case': n, 'input': list(source), 'keys': command, 'native': reference, 'rust': actual}
                for n, ((source, command), reference, actual) in enumerate(zip(cases, native, rust))]
failures = [row for row in observations if row['native'] != row['rust']]
Path('target/native-byte-cursors-differential.json').write_text(json.dumps({
    'vim_executable': str(Path(vim).resolve()), 'vim_sha256': hashlib.sha256(Path(vim).read_bytes()).hexdigest(), 'vim_version': version, 'observed': len(cases),
    'observations': observations, 'failures': failures}, ensure_ascii=False))
assert not failures, failures[:3]
print(f'Native UTF8 motion: {len(cases)} byte payloads/cursors/registers matched Vim 8.2 (engine after load; codec excluded)')
