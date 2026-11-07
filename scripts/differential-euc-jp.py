#!/usr/bin/env python3
"""EUC-JP/JIS X0212の全区点を復号・再符号化して固定Vimへ照合する。"""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

vim = shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
# C1の接頭部でCP932候補を除き、設計既定の順序を保ってEUC-JPを試す。
cases = [[0x80, first, second] for first in range(0xa1, 0xff) for second in range(0xa1, 0xff)]
cases += [[0x80, 0x8f, first, second] for first in range(0xa1, 0xff) for second in range(0xa1, 0xff)]
with tempfile.TemporaryDirectory(prefix='rust-vim-euc-jp-') as directory:
    root = Path(directory)
    for index, case in enumerate(cases):
        (root / str(index)).write_bytes(bytes(case))
    (root / 'inputs.json').write_text(json.dumps(cases))
    (root / 'probe.vim').write_text(r'''
set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofsync nofixeol nobackup nowritebackup
let out=[]
for index in range(0,17671)
 execute 'edit! ' . index
 let item={'lines':getline(1,'$'),'encoding':&fenc,'format':&ff,'endofline':&eol,'bom':&bomb}
 let v:errmsg=''
 silent write!
 let item.error=v:errmsg
 let item.encoded=blob2list(readblob(index))
 call add(out,item)
 bwipeout!
endfor
call writefile([json_encode(out)],'native.json')
qa!
''')
    subprocess.run([vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe.vim'], cwd=root, check=True)
    native = json.loads((root / 'native.json').read_text())
    rust = json.loads(subprocess.check_output(['target/debug/examples/codec-driver', str(root / 'inputs.json'), '--roundtrip'], text=True))
assert len(cases) == len(native) == len(rust) == 17672
encodings = {'utf-8': 'Utf8', 'cp932': 'Cp932', 'euc-jp': 'EucJp', 'latin1': 'Latin1'}
formats = {'unix': 'Unix', 'dos': 'Dos', 'mac': 'Mac'}
observations = []
failures = []
for index, (case, reference, actual) in enumerate(zip(cases, native, rust)):
    text = '\n'.join(line.replace('\n', '\0') for line in reference['lines'])
    expected = {'text': text, 'bytes': list(text.encode()), 'encoding': encodings[reference['encoding']],
                'format': formats[reference['format']], 'endofline': bool(reference['endofline']),
                'bom': bool(reference['bom']), 'encoded': reference['encoded']}
    result = {'case': index, 'input': case, 'native': reference, 'expected': expected, 'rust': actual}
    observations.append(result)
    if expected != actual or reference['error']:
        failures.append(result)
Path('target/euc-jp-differential.json').write_text(json.dumps({'vim_version': version, 'vim_executable': vim,
    'count': len(cases), 'observations': observations, 'failures': failures}, ensure_ascii=False))
assert not failures, failures[:3]
print(f'EUC-JP: {len(cases)} complete decoding and encoding results matched Vim 8.2')
