#!/usr/bin/env python3
"""非正規ASCIIのBOM/CRLF/NUL/末尾修復と実ファイル読込・符号化を固定Vimへ比較する。"""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

vim = shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
cases = []
for first in [0xc0, 0xc1]:
    for second in range(0x80, 0xc0):
        pair = bytes([first, second])
        cases.extend([pair, b'A' + pair + b'B\n', b'A' + pair + b'B\r\n',
                      b'\xef\xbb\xbfA' + pair + b'B\n', b'\xef\xbb\xbfA' + pair + b'B\r\n',
                      pair + b'\0' + pair + b'\n', '日'.encode() + pair + '本\n'.encode(),
                      b'X\r\n' + pair + b'\r\nY\r', pair + b'\xc0', b'\xef\xbb\xbf' + pair + b'\xe0\x80'])
cases += [b'\xc0', b'\xc0\x80', b'A\xc1\x80\xc0', b'\xef\xbb\xbf\xc0', b'\xef\xbb\xbf\xc0\x80',
          b'\xc0\x8d\n', b'\xc0\x8a\n', b'X\r\n\xc1\x80\r\nY\r', b'\xc0\x80\xe0\x80',
          b'\xef\xbb\xbf\xff', b'\xef\xbb\xbf\xc0x', b'\xef\xbb\xbf\xc0\x80\x80', b'\xef\xbb\xbf', b'']
with tempfile.TemporaryDirectory(prefix='rust-vim-overlong-codec-') as directory:
    root = Path(directory)
    for n, source in enumerate(cases):
        (root / str(n)).write_bytes(source)
    (root / 'inputs.json').write_text(json.dumps([list(source) for source in cases]))
    (root / 'probe.vim').write_text(r'''
set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofsync nofixeol nobackup nowritebackup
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
 set noreadonly
 execute 'edit! '.index
 let item={'lines':getline(1,'$'),'bytes':map(getline(1,'$'),'Bytes(v:val)'),'encoding':&fenc,'format':&ff,'endofline':&eol,'bom':&bomb,'readonly':&ro}
 let v:errmsg=''
 silent write!
 let item.encoded=blob2list(readblob(index))
 let item.error=v:errmsg
 call add(output,item)
 bwipeout!
endfor
call writefile([json_encode(output)],'native.json')
qa!
''')
    subprocess.run([vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe.vim'], cwd=root, check=True)
    native = json.loads((root / 'native.json').read_text())
    for n, source in enumerate(cases):
        (root / str(n)).write_bytes(source)
    rust = json.loads(subprocess.check_output(['target/debug/examples/codec-driver', str(root / 'inputs.json'), '--loaded', '--roundtrip', '--read-state'], text=True))
assert len(cases) == len(native) == len(rust) == 1294
encodings = {'utf-8': 'Utf8', 'cp932': 'Cp932', 'euc-jp': 'EucJp', 'latin1': 'Latin1'}
formats = {'unix': 'Unix', 'dos': 'Dos', 'mac': 'Mac'}
observations = []
failures = []
for index, (source, reference, actual) in enumerate(zip(cases, native, rust)):
    raw = b'\n'.join(bytes(0 if byte == 10 else byte for byte in row) for row in reference['bytes'])
    expected = {'text': '\n'.join(row.replace('\n', '\0') for row in reference['lines']), 'bytes': list(raw),
                'encoding': encodings[reference['encoding']], 'format': formats[reference['format']],
                'endofline': bool(reference['endofline']), 'bom': bool(reference['bom']),
                'encoded': reference['encoded'], 'warning': reference['encoded'] != list(source),
                'empty_buffer': source in [b'', b'\xef\xbb\xbf']}
    item = {'case': index, 'input': list(source), 'native': reference, 'expected': expected, 'rust': actual}
    observations.append(item)
    if actual != expected or reference['error']:
        failures.append(item)
Path('target/overlong-codec-differential.json').write_text(json.dumps({'vim_executable': vim, 'vim_version': version,
    'observed': len(cases), 'observations': observations, 'failures': failures}, ensure_ascii=False))
assert not failures, failures[:3]
print(f'Overlong codec: {len(cases)} file reads/text/bytes/options/roundtrips/warnings matched; empty/BOM-only buffers verified')
