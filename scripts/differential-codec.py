#!/usr/bin/env python3
"""全1/2バイト入力の文字コード選択と復号metadataを固定Vimへ照合する。"""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

vim = shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
cases = [[first] for first in range(256)]
cases += [[first, second] for first in range(256) for second in range(256)]
with tempfile.TemporaryDirectory(prefix='rust-vim-codec-') as directory:
    root = Path(directory)
    for index, case in enumerate(cases):
        (root / str(index)).write_bytes(bytes(case))
    (root / 'inputs.json').write_text(json.dumps(cases))
    (root / 'probe.vim').write_text(r'''
set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos
function! Bytes(text)
 let result=[]
 if empty(a:text)
  return result
 endif
 for at in range(0,strlen(a:text)-1)
  call add(result,char2nr(strpart(a:text,at,1),1))
 endfor
 return result
endfunction
let out=[]
for index in range(0,65791)
 execute 'edit! ' . index
 let rows=getline(1,'$')
 let raw=map(copy(rows),'Bytes(v:val)')
 call add(out,{'lines':rows,'bytes':raw,'encoding':&fenc,'format':&ff,'endofline':&eol,'bom':&bomb})
 bwipeout!
endfor
call writefile([json_encode(out)],'native.json')
qa!
''')
    subprocess.run([vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe.vim'], cwd=root, check=True)
    native = json.loads((root / 'native.json').read_text())
    rust = json.loads(subprocess.check_output(['target/debug/examples/codec-driver', str(root / 'inputs.json')], text=True))
assert len(cases) == len(native) == len(rust) == 65792
encodings = {'utf-8': 'Utf8', 'cp932': 'Cp932', 'euc-jp': 'EucJp', 'latin1': 'Latin1'}
formats = {'unix': 'Unix', 'dos': 'Dos', 'mac': 'Mac'}
observations = []
failures = []
for index, (case, reference, actual) in enumerate(zip(cases, native, rust)):
    raw = b'\n'.join(bytes(0 if byte == 10 else byte for byte in line) for line in reference['bytes'])
    expected = {'text': '\n'.join(line.replace('\n', '\0') for line in reference['lines']), 'bytes': list(raw),
                'encoding': encodings[reference['encoding']], 'format': formats[reference['format']],
                'endofline': bool(reference['endofline']), 'bom': bool(reference['bom'])}
    result = {'case': index, 'input': case, 'native': reference, 'expected': expected, 'rust': actual}
    observations.append(result)
    if expected != actual:
        failures.append(result)
Path('target/codec-differential.json').write_text(json.dumps({'vim_version': version, 'vim_executable': vim,
    'count': len(cases), 'observations': observations, 'failures': failures}, ensure_ascii=False))
assert not failures, failures[:3]
print(f'Codec: {len(cases)} complete decoding results matched Vim 8.2')
