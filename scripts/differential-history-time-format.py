#!/usr/bin/env python3
"""履歴時刻の書式を3 timezone・DST・100秒/12時間境界でNativeへ比較する。"""
import json,os,subprocess,tempfile,shutil,datetime
from pathlib import Path

def quote(value):return "'"+str(value).replace("'","''")+"'"
base=1600000000;pairs=[(base+age,base) for age in [-200,-1,0,1,99,100,43199,43200,49000]]
for year,month,day,hour in [(2024,3,10,6),(2024,11,3,5)]:
 stamp=int(datetime.datetime(year,month,day,hour,59,tzinfo=datetime.timezone.utc).timestamp());pairs.append((stamp+180,stamp))
out=[]
for zone in ['UTC0','JST-9','EST5EDT,M3.2.0/2,M11.1.0/2']:
 for now,stamp in pairs:
  with tempfile.TemporaryDirectory() as directory:
   root=Path(directory);source=root/'input';source.write_text('abcdef\n');result=root/'result';script=root/'observer.vim';script.write_text('\n'.join(['call test_settime('+str(stamp)+')','normal! x','call test_settime('+str(now)+')','redir => result','silent undolist','redir END',f'call writefile([json_encode({{"output":result,"history":undotree()}})],{quote(result)})','qa!'])+'\n');env={**os.environ,'TZ':zone};native=subprocess.run([shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(script),str(source)],capture_output=True,env=env,timeout=10);assert native.returncode==0,(native.returncode,native.stderr)
   observation=json.loads(result.read_text());line=next(line for line in observation['output'].splitlines() if line.startswith('     1       1  '));expected=line[16:];program=json.dumps({'now':now,'timestamps':[stamp]});rust=subprocess.run(['target/debug/examples/history-time-driver'],input=program,capture_output=True,text=True,env=env,timeout=10);assert rust.returncode==0,rust.stderr;formatted=json.loads(rust.stdout);item={'zone':zone,'now':now,'timestamp':stamp,'native':observation,'native_formatted':expected,'rust':formatted,'native_exit':native.returncode,'rust_exit':rust.returncode};out.append(item);print(zone,now-stamp,repr(expected),formatted==[expected],flush=True)
Path(os.environ.get('RV_HISTORY_FORMAT_OBSERVATIONS','/tmp/rust-vim-history-format-formal.json')).write_text(json.dumps(out,ensure_ascii=False));assert len(out)==33 and all(i['rust']==[i['native_formatted']] for i in out)
