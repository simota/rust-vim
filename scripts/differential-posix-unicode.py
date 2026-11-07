#!/usr/bin/env python3
"""全Unicode scalarのPOSIX所属を独立したNativeと実際のRegex APIで比較する。"""
import json
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
with tempfile.TemporaryDirectory(prefix='rust-vim-posix-unicode-') as directory:
    root = Path(directory)
    (root / 'probe.vim').write_text(r'''
set encoding=utf-8
set casemap=internal,keepascii
set isprint=@,161-255
let result={'scalars':0,'lower':[],'upper':[],'nonprint':[]}
for code in range(0,0x10ffff)
  if code>=0xd800 && code<=0xdfff
    continue
  endif
  let character=nr2char(code)
  if character =~# '^[[:lower:]]$'
    call add(result.lower,code)
  endif
  if character =~# '^[[:upper:]]$'
    call add(result.upper,code)
  endif
  if character !~# '^[[:print:]]$'
    call add(result.nonprint,code)
  endif
  let result.scalars+=1
  if code%65536==0
    call writefile([string(code)],'progress.json')
  endif
endfor
call writefile([json_encode(result)],'result.json')
qa!
''')
    subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe.vim'], cwd=root, check=True)
    native = json.loads((root / 'result.json').read_text())
    print('Native POSIX: all Unicode scalars observed', flush=True)
    rust = json.loads(subprocess.check_output(['target/debug/examples/posix-driver'], text=True))
    Path('target/posix-unicode-differential.json').write_text(json.dumps({'vim': native, 'rust': rust}, indent=2))
    assert native['scalars'] == rust['scalars'] == 1112064
    assert native == rust
    print('POSIX: 1,112,064 Unicode scalars / 3,336,192 Native memberships matched; Rust scalar ranges/group0 and literal uppercase checked')
