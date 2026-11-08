#!/usr/bin/env python3
"""末尾改行記録のread/undo/範囲保存/再保存/filterを固定Vimと比較する。"""
import hashlib,itertools,json,shutil,subprocess,tempfile
from pathlib import Path
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
driver=str(Path('target/debug/examples/ex-driver').resolve());rows=[];failures=[]
actions=[[],['undo'],['1delete'],['0read {full}'],['read {missing}'],['read {empty}'],['2,3!cat'],['2write! ++bin {first}']]
cases=list(itertools.product(['file','temp','pipe'],[1,2],range(len(actions)),['bin','nobin',None]));assert len(cases)==144
with tempfile.TemporaryDirectory(prefix='rv-binary-eof-') as d:
 root=Path(d)
 for index,(mode,after,action,flag) in enumerate(cases):
  paths={key:str(root/(str(index)+'-'+key)) for key in ['current','tail','full','empty','missing','first','second','third']}
  Path(paths['current']).write_bytes(b'base\nlast\n');Path(paths['tail']).write_bytes(b'tail');Path(paths['full']).write_bytes(b'head\n');Path(paths['empty']).write_bytes(b'')
  commands=['setlocal nobin','set '+('noshelltemp' if mode=='pipe' else 'shelltemp'),str(after)+'read '+(paths['tail'] if mode=='file' else '!cat '+paths['tail'])]+[x.format(**paths) for x in actions[action]]
  commands+=['write!'+(' ++'+flag if flag else '')+' '+paths['second'],'write!'+(' ++'+flag if flag else '')+' '+paths['third']]
  probe=root/'probe';result=root/'result'
  probe.write_text('set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup shell=/bin/sh\nedit '+paths['current']+'\n'+ '\n'.join('silent! '+x for x in commands)+'\ncall writefile([json_encode({"points":map(getline(1,"$"),"str2list(v:val,1)"),"ff":&ff,"fenc":&fenc,"eol":&eol,"bomb":&bomb,"bin":&bin})],'+json.dumps(str(result))+')\nqa!\n')
  proc=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(probe)],capture_output=True,timeout=10)
  ref=json.loads(result.read_text());saved={key:list(Path(paths[key]).read_bytes()) if Path(paths[key]).exists() else None for key in ['first','second','third']}
  for key in saved:Path(paths[key]).unlink(missing_ok=True)
  program=root/'program';program.write_text(json.dumps({'commands':commands,'observe_native_codepoints':True,'observe_file_options':True,'observed_options':['bin']}))
  actual=json.loads(subprocess.check_output([driver,paths['current'],str(program),'--commands'],text=True).splitlines()[-1]);got={key:list(Path(paths[key]).read_bytes()) if Path(paths[key]).exists() else None for key in saved};points=[]
  for n,line in enumerate(ref['points']):
   if n:points.append(10)
   points.extend(line)
  matched=actual['text']==points and actual['file_options']=={k:ref[k] for k in ['ff','fenc','eol','bomb']} and actual['options']['bin']['local']==ref['bin'] and saved==got
  row={'case':[mode,after,action,flag],'commands':commands,'native':ref,'native_exit':proc.returncode,'native_saved':saved,'rust':actual,'rust_saved':got,'matched':matched};rows.append(row)
  if not matched:failures.append(row)
Path('/tmp/rust-vim-binary-eof.json').write_text(json.dumps({'reference':str(Path(vim).resolve()),'sha256':hashlib.sha256(Path(vim).read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False))
print('Binary EOF',len(rows),'failures',len(failures));assert len(rows)==144 and not failures,len(failures)
