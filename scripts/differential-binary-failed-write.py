#!/usr/bin/env python3
"""保存拒否/変換失敗/権限失敗後のno-EOL記録を7条件で比較する。"""
import hashlib,json,shutil,subprocess,tempfile
from pathlib import Path
vim=shutil.which('vim');rows=[]
with tempfile.TemporaryDirectory(prefix='rv-binary-write-marker-') as d:
 p=Path(d);body=p/'body';tail=p/'tail';bad=p/'bad';out=p/'out';program=p/'program';probe=p/'probe';body.write_bytes(b'base\nlast\n');tail.write_bytes('日本'.encode());(p/'dir').mkdir()
 for failed in ['write! ++enc=latin1 '+str(bad),'write ++enc=latin1 '+str(bad),'write '+str(p/'dir'),'write '+str(p/'missing'/'bad'),'write '+str(p/'existing'),'write '+str(p/'readonly'),'write! '+str(p/'readonly')]:
  (p/'existing').write_bytes(b'original\n');(p/'readonly').chmod(0o600) if (p/'readonly').exists() else None;(p/'readonly').write_bytes(b'original\n');(p/'readonly').chmod(0o444)
  commands=['1read '+str(tail),failed,'2write ++bin '+str(out)]
  probe.write_text('set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 nofixeol nofsync nobackup nowritebackup\nedit '+str(body)+'\n'+ '\n'.join('silent! '+c for c in commands)+'\nqa!\n')
  proc=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(probe)],capture_output=True);native=list(out.read_bytes());partial=list(bad.read_bytes()) if bad.exists() else None;out.unlink();bad.unlink(missing_ok=True)
  (p/'existing').write_bytes(b'original\n');(p/'readonly').chmod(0o600);(p/'readonly').write_bytes(b'original\n');(p/'readonly').chmod(0o444)
  program.write_text(json.dumps({'commands':commands}));rust=subprocess.run(['target/debug/examples/ex-driver',str(body),str(program),'--commands'],capture_output=True,text=True,check=True);got=list(out.read_bytes());out.unlink();bad.unlink(missing_ok=True)
  rows.append({'commands':commands,'native':native,'native_partial':partial,'rust':got,'native_exit':proc.returncode,'matched':native==got})
Path('/tmp/rust-vim-binary-failed-write-marker.json').write_text(json.dumps({'reference':str(Path(vim).resolve()),'sha256':hashlib.sha256(Path(vim).read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':[r for r in rows if not r['matched']]},ensure_ascii=False));print('Failed write marker',len(rows),'failures',sum(not r['matched'] for r in rows));assert len(rows)==7 and all(r['matched'] for r in rows)
