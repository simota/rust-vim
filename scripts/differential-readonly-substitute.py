#!/usr/bin/env python3
"""readonly置換の完了/実SIGINT中断をNative全状態へ照合する。"""
import json,subprocess,tempfile
from pathlib import Path
from readonly_reference import ROOT, VERSION, MARKS, native

CASES=[]
def add(prelude,command,answer='',after='',initial='aba\nba'):
 for interrupted in [False,True]:CASES.append(dict(initial=initial,prelude=prelude,command=command,answer=answer,after=after,interrupted=interrupted,normal=False))
# 先行16入力を先頭へ保持する。
for prelude in ['', 'G']:
 for command,answer in [('%s/a/A/g',''),(r'%s/a\nb/Z/g',''),(r'%s/\n//',''),('%s/a/Z/gc','yq')]:add(prelude,command,answer)
for command,answer in [('%s/a/A/g',''),(r'%s/a\nb/Z/g',''),(r'%s/\n//',''),('%s/a/Z/gc','yq')]:add('yyG',command,answer)
add('G','%s/a/a/g')
for answer,after in [('a',''),('l',''),('ny','n')]:add('yyG','%s/a/Z/gc',answer,after)
add('yyG',r'%s/a/A\rB/gc','y','q')
add('G',r'%s/a/\r/g')
add('G','%s/a/A/g',initial='  aba\nba')
add(':set noro\r:s/b/Q/\ru:set ro\r','s/a/~X/')
for command in ['&','&&','~']:add(':set noro\r:s/a/Z/g\ru:set ro\r',command)
for command in ['x','i','a','I','A','o','O','u','\x12','g-']:CASES.append(dict(initial='aba\nba',prelude='',command=command,answer='',after='',interrupted=True,normal=True))
add('yyG',r'%s/a/A\rB\rC/g')
add('yyG',r'%s/a/A\rB\rC/gc','y','q')
assert len(CASES)==60
rows=[]
output=ROOT/'target/readonly-substitute-differential.json'
failures=[]
for index,case in enumerate(CASES):
 with tempfile.TemporaryDirectory(prefix='rv-w10-sub-state-') as directory:
  root=Path(directory)
  reference,error,screen,raw=native(root=root,**case)
  native_history=reference['history'];reference['history']={k:native_history[k] for k in ['seq_cur','seq_last','save_cur','save_last']}
  payload=case['command'] if case['normal'] else ':'+case['command']+'\r'
  keys=':set ro\r'+case['prelude']+payload+case['answer']+(case['after'] if not case['interrupted'] else '')
  program={'commands':[],'startup_cursor':True,'keys':keys,'physical_keys':True,'setup_as_keys':True,'key_delay_ms':10,'interrupt_readonly_warning':case['interrupted'],'observed_registers':'.:/%#','observed_marks':MARKS,'observe_modified':True,'time_steps':{}}
  plan=root/'program';plan.write_text(json.dumps(program));actual=json.loads(subprocess.check_output([str(ROOT/'target/debug/examples/ex-driver'),str(root/'source'),str(plan),'--commands'],text=True,timeout=10));actual['history']={k:actual['history'][k] for k in reference['history']}
  differences=[key for key in reference if reference[key]!=actual[key]]
  row={'input':case,'native':reference,'rust':actual,'native_error':error,'native_history':native_history,'native_post_screen':screen,'native_raw':raw,'differences':differences};rows.append(row)
  assert (root/'source').read_bytes()==(case['initial']+'\n').encode()
  if differences:
   failures.append(row)
   if len(failures)==1:(ROOT/'target/readonly-substitute-first-failure.json').write_text(json.dumps(row,ensure_ascii=False,indent=2))
  output.write_text(json.dumps({'vim_version':VERSION,'observations':rows,'failures':failures},ensure_ascii=False,separators=(',',':')))
  if index%5==0 or differences:print('readonly substitution',index+1,'/',len(CASES),'differences',differences,flush=True)
assert len(rows)==60
assert not failures,[(r['input'],r['differences']) for r in failures]
print('Readonly substitution: 60 full states/modified/undo counters/source bytes matched',flush=True)
