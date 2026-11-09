#!/usr/bin/env python3
"""NativeのSJIS/CP932全復号文字と境界文字を7つのNamed encodingへ符号化比較する。"""
import hashlib,json,shutil,subprocess,sys,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
unit_proof=Path('/tmp/rust-vim-japanese-codec-units.json')
if not unit_proof.exists():subprocess.run([sys.executable,'scripts/differential-japanese-codec-units.py'],check=True)
units=json.loads(unit_proof.read_text());assert units['observed']==197376 and not units['failures']
points=set(range(1024))|{0x20ac,0x1f600,0x10ffff}
for row in units['observations']:points.update(ord(c) for c in row['expected']['text'])
assert not any(0xd800<=v<=0xdfff for v in points)
points=sorted(points);cases=[list(('A'+chr(value)+'B\n').encode()) for value in points];encodings=['sjis','cp932','ms932','8bit-ms932','2byte-ms932','windows-31j','8bit-windows-31j','2byte-windows-31j'];rows=[];failures=[]
with tempfile.TemporaryDirectory(prefix='rv-japanese-encode-') as d:
 root=Path(d);(root/'inputs').write_text(json.dumps(cases));(root/'count').write_text(str(len(cases)))
 for n,body in enumerate(cases):(root/str(n)).write_bytes(bytes(body))
 for encoding in encodings:
  (root/'encoding').write_text(encoding)
  (root/'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup
let encoding=readfile('encoding')[0]
let rows=[]
for n in range(str2nr(readfile('count')[0]))
 enew!
 silent! execute 'edit! ++enc=utf-8 ++ff=unix '.n
 call delete('encoded')
 let v:errmsg=''
 silent! execute 'write! ++enc='.encoding.' encoded'
 let error=v:errmsg
 call add(rows,{'error':error,'bytes':filereadable('encoded') ? blob2list(readblob('encoded')) : v:null})
 bwipeout!
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
  subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=180);refs=json.loads((root/'result').read_text());actual=json.loads(subprocess.check_output(['target/debug/examples/codec-driver',str(root/'inputs'),'--encoding',encoding,'--encode'],text=True));assert len(refs)==len(actual)==len(cases)
  for n,(ref,got) in enumerate(zip(refs,actual)):
   valid_error=not ref['error'] or (ref['error'].startswith('E513:') or ref['error'].startswith('"encoded" E513:'))
   expected=None if ref['error'] else ref['bytes'];match=got['bytes']==expected and valid_error
   row={'encoding':encoding,'codepoint':points[n],'input':cases[n],'native':ref,'rust':got,'matched':match};rows.append(row)
   if not match:failures.append(row)
  print(encoding,len(cases),'encoder observations; total failures',len(failures),flush=True)
Path('/tmp/rust-vim-japanese-codec-encode.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'repertoire_count':len(cases),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False));assert len(rows)==len(cases)*8 and not failures,len(failures)
print('Named Japanese encoders matched',len(rows))
