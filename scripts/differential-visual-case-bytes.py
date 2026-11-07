#!/usr/bin/env python3
"""非正規ASCII列のVisual小文字化を実load/保存byteとcursorで固定Vimへ照合する。"""
import tempfile,json,subprocess,shutil
from pathlib import Path
vim=shutil.which('vim')
version=subprocess.check_output([vim,'--version'],text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
obs=[]
for value in range(128):
 raw=bytes([0xc0+(value>>6),0x80+(value&63)]);initial=b'A'+raw+b'B\n'
 with tempfile.TemporaryDirectory(prefix='rust-vim-raw-lower-') as d:
  root=Path(d);p=root/'in';p.write_bytes(initial)
  cursor=root/'cursor'
  subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es',str(p),'-c','normal! Vu', '-c','w!','-c',"call writefile([json_encode(getpos('.')[1:2])],"+json.dumps(str(cursor))+")",'-c','qa!'],check=True)
  native=p.read_bytes();p.write_bytes(initial);program=root/'program';program.write_text(json.dumps({'commands':['normal! Vu','w!'],'keys':''}));r=subprocess.run(['target/debug/examples/ex-driver',str(p),str(program),'--commands'],check=True,capture_output=True)
  obs.append({'value':value,'input':list(initial),'native':list(native),'rust':list(p.read_bytes()),'native_cursor':json.loads(cursor.read_text()),'rust_cursor':json.loads(r.stdout)['cursor']})
fail=[x for x in obs if x['native']!=x['rust'] or x['native_cursor']!=x['rust_cursor']]
Path('target/visual-case-bytes-differential.json').write_text(json.dumps({'vim_version':version,'vim_executable':vim,'observed':len(obs),'observations':obs,'failures':fail},indent=2))
assert len(obs)==128
assert not fail,fail[:1]
print('Visual case bytes: 128 actual saves and cursors matched')
