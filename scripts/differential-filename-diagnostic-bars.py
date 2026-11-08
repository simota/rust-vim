import json,os,sys,subprocess,tempfile
from pathlib import Path
sys.path.insert(0,'scripts')
from mapping_reference import native_state
os.environ['SHELL']='/bin/sh';rows=[]
for operation,tail in [(op,tail) for op in ['edit','read','write!'] for tail in ['', ' | set ignorecase']]:
 with tempfile.TemporaryDirectory(prefix='rust-vim-filename-diagnostic-bar-state-') as d:
  root=Path(d);(root/'vim-other').write_text('X\nY\n');keys='G$ma:'+operation+r' %:s/input/other/:s/\(/X/'+tail+'\r'
  expected=native_state('a\nb','',keys,root,time_steps={0:1000},observed_options=['ignorecase']);expected.pop('history')
  (root/'program').write_text(json.dumps({'commands':[],'keys':keys+'\x1b','physical_keys':True,'setup_as_keys':True,'key_delay_ms':10,'time_steps':{'0':1000},'observed_options':['ignorecase'],'observe_message':True}))
  r=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(root/'vim-input'),str(root/'program'),'--commands'],text=True,timeout=10));r.pop('history');message=r.pop('message')
  rows.append({'operation':operation,'keys':keys,'native':expected,'rust':r,'message':message,'match':expected==r});print(operation,'options',expected['options'],r['options'],'colon',expected['registers'][':'],r['registers'][':'],'match',expected==r,flush=True)
Path('/tmp/rust-vim-filename-diagnostic-bars.json').write_text(json.dumps(rows,ensure_ascii=False,indent=2))

assert len(rows)==6 and all(row["match"] for row in rows),[(r["operation"],r["keys"]) for r in rows if not r["match"]]
print("Filename diagnostics: six complete bar/no-bar states matched Native")
