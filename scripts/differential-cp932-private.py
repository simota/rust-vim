#!/usr/bin/env python3
"""CP932の全1880私用文字をNativeの読込/書込byteと比較する。"""
import json,shutil,subprocess,tempfile
from pathlib import Path
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
cases=[[lead,trail] for lead in range(0xf0,0xfa) for trail in [*range(0x40,0x7f),*range(0x80,0xfd)]]
assert len(cases)==1880
with tempfile.TemporaryDirectory(prefix='rv-cp932-private-') as d:
 root=Path(d);(root/'saved').mkdir()
 for i,data in enumerate(cases):(root/str(i)).write_bytes(bytes(data))
 (root/'inputs').write_text(json.dumps(cases))
 (root/'probe').write_text('''set enc=utf-8 nofixeol nofsync nobackup nowritebackup
let result=[]
for index in range(1880)
 execute 'edit! ++enc=cp932 '.index
 let row={'points':str2list(getline(1),1),'readonly':&ro}
 let v:errmsg=''
 silent! execute 'write! saved/'.index
 let row.error=v:errmsg
 call add(result,row)
 bwipeout!
endfor
call writefile([json_encode(result)],'native')
qa!
''')
 subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,check=True,timeout=120)
 native=json.loads((root/'native').read_text())
 rust=json.loads(subprocess.check_output(['target/debug/examples/codec-driver',str(root/'inputs'),'--encoding','cp932','--loaded','--roundtrip','--read-state','--native-codepoints'],text=True))
 rows=[]
 for i,(ref,actual) in enumerate(zip(native,rust,strict=True)):
  saved=list((root/'saved'/str(i)).read_bytes());matched=ref['points']==actual['text'] and saved==actual['encoded']==cases[i] and not ref['error'] and not ref['readonly'] and not actual['warning']
  rows.append({'input':cases[i],'native':ref,'native_saved':saved,'rust':actual,'matched':matched})
 Path('/tmp/rust-vim-cp932-private.json').write_text(json.dumps({'observed':len(rows),'observations':rows,'failures':[row for row in rows if not row['matched']]},ensure_ascii=False))
 assert len(rows)==1880 and all(row['matched'] for row in rows)
 print('CP932 private use: 1880 complete decoding/saving/readonly states matched')
