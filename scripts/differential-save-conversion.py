"""保存変換30条件の全状態・診断・保存byteを保持し、設計997の保護を別判定する。"""
from pathlib import Path
import json,sys,subprocess,os,tempfile
from mapping_reference import native_state
repository=Path(__file__).resolve().parents[1]
fixture=tempfile.TemporaryDirectory(prefix='rv-save-conversion-')
B=Path(os.environ.get('RV_SAVE_CONVERSION_FIXTURE',fixture.name));B.mkdir(parents=True,exist_ok=True)
output=Path(os.environ.get('RV_SAVE_CONVERSION_OBSERVATIONS',repository/'target/save-conversion.json'));output.parent.mkdir(parents=True,exist_ok=True)
destination=B/'written';rows=[]
cases=[('unavailable',b'alpha\n beta\nlast\n','wq','not-a-codec',False),('fallback','alpha\n日本\nlast\n'.encode(),'write!','not-a-codec',False),('latin1-valid','alpha\ncafé\nlast\n'.encode(),'write','latin1',False),('cp932-valid','alpha\n日本\nlast\n'.encode(),'write','cp932',False),('latin1-protected','alpha\n日本\nlast\n'.encode(),'write','latin1',True),('cp932-protected','alpha\n🙂\nlast\n'.encode(),'write','cp932',True)]
cases += [('latin1-force-protected','alpha\n日本\nlast\n'.encode(),'write!','latin1',True),('cp932-force-protected','alpha\n🙂\nlast\n'.encode(),'write!','cp932',True)]
cases += [('utf16-bom',b'\xef\xbb\xbf'+'alpha\n日本\nlast\n'.encode(),'write','utf-16le',False),('latin1-dos','alpha\r\ncafé\r\nlast\r\n'.encode(),'write','latin1',False)]
try:
 for name,initial,verb,codec,protected in cases:
  for response in ['y','n','Yy']:
   i=len(rows);root=B/str(i);root.mkdir(exist_ok=True);command=f'3,1{verb} ++enc={codec} {destination}';keys=':'+command+'\r'+response;destination.unlink(missing_ok=True);before_destination=list(b'sentinel\n') if 'force-protected' in name else None
   if before_destination is not None:destination.write_bytes(bytes(before_destination))
   native=native_state(initial.decode().rstrip('\n'),'',keys,root,observed_options=['nu'],capture_messages=True,finish_normal_observation=True);meta=json.loads((root/'observer-exit.json').read_text());source=root/'vim-input';native_file=list(source.read_bytes());native_destination=list(destination.read_bytes()) if destination.exists() else None;destination.unlink(missing_ok=True)
   if before_destination is not None:destination.write_bytes(bytes(before_destination))
   source.write_bytes(initial);program=root/'program.json';program.write_text(json.dumps({'commands':[],'keys':keys+'\x1b','physical_keys':True,'observe_output':True,'observe_range_confirmation':True,'observed_options':['nu']}));run=subprocess.run([str(repository/'target/debug/examples/ex-driver'),str(source),str(program),'--commands'],capture_output=True,text=True,timeout=10);(root/'rust-stdout').write_text(run.stdout);(root/'rust-stderr').write_text(run.stderr);assert run.returncode==0,run.stderr;rust=json.loads(run.stdout);rust_destination=list(destination.read_bytes()) if destination.exists() else None
   row={'case':i,'kind':name,'protected':protected,'before_destination':before_destination,'initial':list(initial),'command':command,'response':response,'keys':keys,'native_meta':meta,'native':native,'rust':rust,'native_file':native_file,'rust_file':list(source.read_bytes()),'native_destination':native_destination,'rust_destination':rust_destination,'rust_exit':run.returncode};row['differences']=[field for field in native if native[field]!=rust.get(field)]
   if native_file!=row['rust_file'] or native_file!=list(initial):row['differences'].append('source')
   if native_destination!=rust_destination:row['differences'].append('destination')
   rows.append(row);output.write_text(json.dumps(rows));print(i,name,response,row['differences'],flush=True);assert meta['mode']=='n'
   if protected:
    row['protection_passed']=rust_destination==before_destination and row['rust_file']==list(initial) and rust['text']==native['text']
    row['unexplained']=[field for field in row['differences'] if field not in ['output','destination']]
   else:
    if response=='n' or name=='unavailable':expected=None
    elif name=='fallback':expected=list(initial)
    elif name in ['latin1-valid','latin1-dos']:expected=list(initial.decode().encode('latin1'))
    elif name=='cp932-valid':expected=list(initial.decode().encode('cp932'))
    else:expected=list(b'\xff\xfe'+initial.decode('utf-8-sig').encode('utf-16le'))
    row['expected_destination']=expected
    if native_destination!=expected or rust_destination!=expected:row['differences'].append('independent target')
   output.write_text(json.dumps(rows))
 assert len(rows)==30 and not any(r['differences'] for r in rows if not r['protected'])
 assert all(r['protection_passed'] and not r['unexplained'] for r in rows if r['protected'])
finally:
 output.write_text(json.dumps(rows))
 fixture.cleanup()

print('Save conversion: 18 complete states/diagnostics/files matched; 12 explicit design-protection cases preserved with all Native differences retained',flush=True)
