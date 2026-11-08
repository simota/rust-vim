#!/usr/bin/env python3
"""shell起動失敗後のtempfile/pipe入力のno-EOL所有を8件比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995';rows=[];failures=[]
with tempfile.TemporaryDirectory(prefix='rv-binary-shell-marker-') as d:
 p=Path(d);body=p/'body';tail=p/'tail';child=p/'child';out=p/'out';tail.write_bytes(b'tail')
 cases=[(temporary,line_range,binary) for binary in [False,True] for temporary,line_range in itertools.product([True,False],['','2'])]
 for temporary,line_range,binary in cases:
  body.write_bytes(b'base\nlast\n');child.unlink(missing_ok=True);out.unlink(missing_ok=True)
  commands=['set shell='+str(p/'missing-shell'),'set '+('stmp' if temporary else 'nostmp'),'1read '+str(tail),line_range+'write !cat >'+str(child),'2write ++bin '+str(out)]
  if binary:commands.insert(3,'setlocal bin')
  (p/'probe').write_text('set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 nofixeol nofsync nobackup nowritebackup\nedit '+str(body)+'\n'+ '\n'.join('silent! '+cmd for cmd in commands)+'\nqa!\n')
  proc=subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(p/'probe')],capture_output=True);native=list(out.read_bytes());native_child=list(child.read_bytes()) if child.exists() else None;out.unlink();child.unlink(missing_ok=True)
  (p/'program').write_text(json.dumps({'commands':commands}));rust=subprocess.run(['target/debug/examples/ex-driver',str(body),str(p/'program'),'--commands'],capture_output=True,text=True,check=True);got=list(out.read_bytes());got_child=list(child.read_bytes()) if child.exists() else None
  row={'binary':binary,'temporary':temporary,'range':line_range,'commands':commands,'native':native,'native_child':native_child,'rust':got,'rust_child':got_child,'native_exit':proc.returncode,'matched':native==got and native_child==got_child};rows.append(row)
  if not row['matched']:failures.append(row)
Path('/tmp/rust-vim-binary-shell-spawn.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False));print('Shell failed marker',len(rows),'failures',len(failures));assert len(rows)==8 and not failures
