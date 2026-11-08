#!/usr/bin/env python3
"""既存4codecの101別名を2020読込/edit/保存条件で固定Vimと比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));version=subprocess.check_output([str(vim),'--version'],text=True);assert version.splitlines()[1]=='Included patches: 1-3995'
from codec_alias_cases import ALIASES as aliases
data=[b'A\x80B\n',b'\xef\xbb\xbfA\n',b'\x93\xfa\n',b'\xc6\xfc\n',b'A\n']
cases=[(alias,list(body),binary,verb) for alias,body,binary,verb in itertools.product(aliases,data,[False,True],['edit','read'])];assert len(cases)==2020
with tempfile.TemporaryDirectory(prefix='rv-next-alias-') as d:
 root=Path(d);(root/'saved').mkdir()
 for n,(_,body,_,_) in enumerate(cases):(root/str(n)).write_bytes(bytes(body))
 (root/'cases').write_text(json.dumps(cases));(root/'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup
let rows=[]
let cases=json_decode(join(readfile('cases'),"\n"))
for n in range(len(cases))
 let c=cases[n]
 enew!
 setlocal fenc=utf-8 ff=unix eol nobomb
 execute 'setlocal '.(c[2] ? 'bin' : 'nobin')
 call setline(1,'base')
 let v:errmsg=''
 silent! execute c[3].(c[3]=='edit' ? '!' : '').' ++enc='.c[0].' '.n
 let row={'input':c,'error':v:errmsg,'text':map(getline(1,'$'),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")'),'fenc':&fenc,'ff':&ff,'bom':&bomb,'eol':&eol,'binary':&bin,'readonly':&ro}
 let v:errmsg=''
 silent! execute 'write! saved/'.n
 let row.write_error=v:errmsg
 call add(rows,row)
 bwipeout!
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
 proc=subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=120)
 rows=json.loads((root/'result').read_text());assert len(rows)==2020
 for i,row in enumerate(rows):row['saved']=list((root/'saved'/str(i)).read_bytes()) if (root/'saved'/str(i)).exists() else None
 Path('/tmp/rust-vim-codec-alias-read-native.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'version':version,'native_exit':proc.returncode,'observed':len(rows),'observations':rows},ensure_ascii=False,indent=2));print('Native-only alias observations',len(rows))

import hashlib,json,subprocess,tempfile
from pathlib import Path
refs=json.loads(Path('/tmp/rust-vim-codec-alias-read-native.json').read_text())['observations'];assert len(refs)==2020
rows=[];failures=[];driver='target/debug/examples/ex-driver'
with tempfile.TemporaryDirectory(prefix='rv-prototype-alias-') as d:
 p=Path(d);current=p/'current';other=p/'other';saved=p/'saved'
 for ref in refs:
  alias,data,binary,verb=ref['input'];current.write_bytes(b'base\n');other.write_bytes(bytes(data));saved.unlink(missing_ok=True)
  command=verb+('!' if verb=='edit' else '')+' ++enc='+alias+' '+str(other)
  program=p/'program';program.write_text(json.dumps({'commands':['setlocal '+('bin' if binary else 'nobin'),command,'write! '+str(saved)],'observe_file_options':True,'observe_native_codepoints':True,'observed_options':['bin']}))
  actual=json.loads(subprocess.check_output([driver,str(current),str(program),'--commands'],text=True).splitlines()[-1]);points=[]
  for n,line in enumerate(ref['text']):
   if n:points.append(10)
   points.extend(line)
  got=list(saved.read_bytes()) if saved.exists() else None;expected=None if ref['write_error'] else ref['saved'];options={'ff':ref['ff'],'fenc':ref['fenc'],'eol':ref['eol'],'bomb':ref['bom']}
  match=actual['text']==points and actual['file_options']==options and actual['options']['bin']['local']==ref['binary'] and got==expected and not ref['error'];row={'native':ref,'rust':actual,'saved':got,'matched':match};rows.append(row)
  if not match:failures.append(row)
proof={'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'alias_count':len(aliases),'observed':len(rows),'observations':rows,'failures':failures}
Path('/tmp/rust-vim-codec-alias-read.json').write_text(json.dumps(proof,ensure_ascii=False));print('Codec alias read/edit',len(rows),'failures',len(failures));assert len(rows)==2020 and not failures
