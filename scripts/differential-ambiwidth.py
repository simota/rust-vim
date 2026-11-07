#!/usr/bin/env python3
"""ambiwidthの移動・Visual・normal・矩形貼付をNativeの全状態へ照合する。"""
import json,os,shutil,subprocess,tempfile
from pathlib import Path
from mapping_reference import native_state
assert subprocess.check_output([shutil.which('vim'),'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
cases=[]
for glyph in ['·','Ω','α','─','é','¡','®','±','∞','§','Ⅷ','№']:
 for width in ['single','double']:
  for keys in ['lj','vljy','lvyjp',':normal! lj\r']:
   cases.append({'initial':glyph+'x\nabcdefghijklmnopqrstuvwxyz','width':width,'keys':keys})
for initial in ['·····\tX\nabcdefghijklmnopqrstuvwxyz','a'*79+'·Z\nabcdefghijklmnopqrstuvwxyz','a'*78+'·\tZ\nabcdefghijklmnopqrstuvwxyz']:
 for width in ['single','double']:
  for keys in ['$j','l$jkyy','vljd','vlyjp']:
   cases.append({'initial':initial,'width':width,'keys':keys})
for width in ['single','double']:
 for keys in ['"ap','l"aP','l"a2p','"a2P']:
  cases.append({'initial':'·x\n··y','width':width,'keys':keys,'block':True})
observations=[];failures=[];output=Path(os.environ.get('RV_AMBIWIDTH_OBSERVATIONS','/tmp/rust-vim-ambiwidth-states.json'))
for index,case in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-ambiwidth-state-') as directory:
  root=Path(directory);setup='set ambw='+case['width'];native_setup=setup
  if case.get('block'):native_setup+='|call setreg("a",["Z","Y"],"\\<C-v>3")'
  native=native_state(case['initial'],native_setup,case['keys'],root)
  source=root/'vim-input';native_file=list(source.read_bytes());source.write_text(case['initial']+'\n')
  program={'commands':[setup],'keys':case['keys']+'\x1b','physical_keys':True,'setup_as_keys':True,'key_delay_ms':10}
  if case.get('block'):program['registers']=[['a','Z\nY','\x163']]
  (root/'program.json').write_text(json.dumps(program));result=subprocess.run(['target/debug/examples/ex-driver',str(source),str(root/'program.json'),'--commands'],capture_output=True,text=True,timeout=10);assert result.returncode==0,(case,result.stderr)
  actual=json.loads(result.stdout);item={'case':index,'input':case,'native':native,'rust':actual,'native_file':native_file,'rust_file':list(source.read_bytes()),'observer_exit':json.loads((root/'observer-exit.json').read_text())};observations.append(item)
  if native!=actual or item['native_file']!=item['rust_file']:failures.append(item)
  output.write_text(json.dumps({'observations':observations,'failures':failures},ensure_ascii=False))
  if index%20==0:print('ambiwidth states',index,len(cases),'failures',len(failures),flush=True)
assert len(cases)==len(observations)==128
assert not failures,[i['case'] for i in failures]
print('ambiwidth: 128 complete states and file bytes matched')
