import json,subprocess,tempfile,shutil
from pathlib import Path
from native_observation import run_with_idle_stdin
rows=[];output=Path('/tmp/rust-vim-shell-pipe-bytes.json');vim=shutil.which('vim')
for stmp in [True,False]:
 for mode,command in [('read','2r !'),('replace','%!')]:
  for data in [b'A\xff\0\n',b'\xef\xbb\xbfA\n',b'A\r\nB\r\n',b'\xc0\x8aB\n',b'\x82\xa0\n',b'\xa4\xa2\n',b'A\rB\n']:
   with tempfile.TemporaryDirectory(prefix='rust-vim-shell-io-next-bytes-') as d:
    root=Path(d);body=root/'body';body.write_bytes(b'  aaa\nbbb\n');child=root/'child.py';child.write_text('import sys\n'+('sys.stdin.buffer.read()\n' if mode=='replace' else '')+'sys.stdout.buffer.write('+repr(data)+')\n');state=root/'state';saved=root/'saved';script=root/'probe.vim';script.write_text('set shell=/bin/sh '+('stmp' if stmp else 'nostmp')+'\nset fileencodings=utf-8,cp932,euc-jp,latin1\nedit '+str(body)+'\nsilent! '+command+'/usr/bin/python3 '+str(child)+'\ncall writefile([json_encode({"lines":getline(1,"$"),"cursor":getpos(".")[1:2],"start":getpos("\'["),"end":getpos("\']"),"fenc":&fenc,"ff":&ff,"eol":&eol,"error":v:errmsg})],"'+str(state)+'")\nsilent! write! '+str(saved)+'\nqa!\n');
    native_args=[vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(script)]
    if stmp:
     proc=subprocess.run(native_args,stdin=subprocess.DEVNULL,capture_output=True,timeout=10)
    else:
     proc=run_with_idle_stdin(native_args,capture_output=True,timeout=10)
    row={'shelltemp':stmp,'mode':mode,'output':list(data),'exit':proc.returncode,'state':json.loads(state.read_text()),'saved':list(saved.read_bytes()),'original':list(body.read_bytes())};rows.append(row)
    rust_saved=root/'rust-saved';program=root/'program.json';program.write_text(json.dumps({'commands':['set shell=/bin/sh '+('stmp' if stmp else 'nostmp'),command+'/usr/bin/python3 '+str(child),'write! '+str(rust_saved)]}))
    result=subprocess.run(['target/debug/examples/ex-driver',str(body),str(program),'--commands'],capture_output=True,text=True,timeout=10);assert result.returncode==0,result.stderr
    row['rust_saved']=list(rust_saved.read_bytes());row['rust']=json.loads(result.stdout.splitlines()[-1]);row['matched']=row['saved']==row['rust_saved'] and row['state']['cursor']==row['rust']['cursor'] and body.read_bytes()==b'  aaa\nbbb\n';output.write_text(json.dumps(rows,indent=2));assert row['matched'],row
    print(stmp,mode,repr(data),'saved bytes/cursor matched',flush=True)

print('Shell tempfile/pipe: bytes/cursor/original file matched with design fileencodings',len(rows))
