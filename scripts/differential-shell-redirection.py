#!/usr/bin/env python3
"""shellredirの実argv・stdio・byte・終了状態を固定Nativeへ比較する。"""
import json,os,re,shutil,subprocess,tempfile
from pathlib import Path
from native_observation import read_native_json
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
os.environ['SHELL']='/bin/sh';driver=str(Path('target/debug/examples/filter-command-driver').resolve());rows=[];output=Path('/tmp/rust-vim-shell-redirection.json')
for temporary in [True,False]:
 for quoted_fish in [False,True]:
  for redirect in ['>','>%s 2>&1','> %s 2>&1','> %s','>%s %% 2>&1','>"%s" 2>&1','>%%s','']:
   for mode,command in [('replace','%!'),('read','r !'),('write','w !')]:
    with tempfile.TemporaryDirectory(prefix='rust-vim-shell-redirection-') as d:
     root=Path(d);body=root/'body';body.write_bytes(b'one\ntwo\n');wrapper=root/('fish' if quoted_fish else 'capture-sh');argv=root/'argv';child=root/'child.py';child_state=root/'child-state';raw_output=root/'output'
     wrapper.write_text('#!/usr/bin/python3\nimport json,sys,subprocess,re\nfrom pathlib import Path\nPath('+repr(str(argv))+').write_text(json.dumps(sys.argv[1:]))\nr=subprocess.run(["/bin/sh",*sys.argv[1:]])\npaths=re.findall(r"/tmp/v[^ /\\\"()]+/\\d+",sys.argv[-1])\nif '+repr(mode!='write')+' and paths and Path(paths[-1]).exists():Path('+repr(str(raw_output))+').write_bytes(Path(paths[-1]).read_bytes())\nraise SystemExit(r.returncode)\n');wrapper.chmod(0o700)
     child.write_text('import os,stat,sys,json\nfrom pathlib import Path\nbody=sys.stdin.buffer.read() if '+repr(mode!='read')+' else b""\nPath('+repr(str(child_state))+').write_text(json.dumps({"input":list(body),"tty":[os.isatty(i) for i in range(3)],"regular":[stat.S_ISREG(os.fstat(i).st_mode) for i in range(3)],"fifo":[stat.S_ISFIFO(os.fstat(i).st_mode) for i in range(3)]}))\nsys.stdout.buffer.write(b"OUT\\n");sys.stdout.buffer.flush();sys.stderr.buffer.write(b"ERR\\n");sys.stderr.buffer.flush()\n')
     script=root/'probe.vim';state=root/'state';shell_value=('"'+str(wrapper)+'"') if quoted_fish else str(wrapper);script.write_text('set shell='+shell_value.replace('"','\\"')+' '+('stmp' if temporary else 'nostmp')+'\nset srr='+redirect.replace(' ','\\ ').replace('"','\\"')+'\nedit '+str(body)+'\nsilent! '+command+'/usr/bin/python3 '+str(child)+'\ncall writefile([json_encode({"error":v:errmsg,"status":v:shell_error,"srr":&srr,"lines":getline(1,"$")})],"'+str(state)+'")\nqa!\n')
     # Keep stdin idle while Vim polls for keys during a pipe-based shell command.
     # EOF on /dev/null can exit silent Ex before the script writes its observation.
     if temporary:
      native_proc=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(script)],stdin=subprocess.DEVNULL,capture_output=True,timeout=10)
     else:
      read_end, write_end = os.pipe()
      try:
       native_proc=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(script)],stdin=read_end,capture_output=True,timeout=10)
      finally:
       os.close(read_end)
       os.close(write_end)
     native=read_native_json(state,native_proc,{'index':len(rows),'temporary':temporary,'quoted_fish':quoted_fish,'redirect':redirect,'mode':mode})
     native_argv=json.loads(argv.read_text());native_child=json.loads(child_state.read_text()) if child_state.exists() else None;native_output=list(raw_output.read_bytes()) if raw_output.exists() else None;native_output=list(('\n'.join(native['lines'][2:] if mode=='read' else native['lines'])+'\n').encode()) if not temporary and mode!='write' else native_output
     request={'shell':list(os.fsencode(shell_value)),'temporary':temporary,'flag':list(b'-c'),'quote':[],'escape':[],'shellquote':[],'script':list(('/usr/bin/python3 '+str(child)).encode()),'cwd':str(root),'input':list(b'one\ntwo\n'),'mode':mode,'redirect':list(redirect.encode())};(root/'request').write_text(json.dumps(request));raw_output.unlink(missing_ok=True);child_state.unlink(missing_ok=True)
     rust_proc=subprocess.run([driver,str(root/'request')],stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=10);assert rust_proc.returncode==0,rust_proc.stderr;rust=json.loads(rust_proc.stdout.splitlines()[-1]);rust_argv=json.loads(argv.read_text());rust_child=json.loads(child_state.read_text()) if child_state.exists() else None
     def normalized(args,native):
      text=args[-1]
      if native:
       paths=re.findall(r'/tmp/v[^ /"()]+/\d+',text)
       for i,path in enumerate(dict.fromkeys(paths)):text=text.replace(path,'<INPUT>' if mode!='read' and i==0 else '<OUTPUT>')
      else:text=re.sub(r'/tmp/rust-vim-filter-[^ /"()]+/input','<INPUT>',text);text=re.sub(r'/tmp/rust-vim-filter-[^ /"()]+/output','<OUTPUT>',text)
      return args[:-1]+[text]
     row={'temporary':temporary,'quoted_fish':quoted_fish,'redirect':redirect,'mode':mode,'native':native,'native_argv':native_argv,'rust_argv':rust_argv,'native_normalized':normalized(native_argv,True),'rust_normalized':normalized(rust_argv,False),'native_child':native_child,'rust_child':rust_child,'native_output':native_output,'rust':rust,'native_exit':native_proc.returncode};rows.append(row);output.write_text(json.dumps(rows,indent=2))
     assert row['native_normalized']==row['rust_normalized'] and native_child==rust_child,row
     assert bool(native['error'])==('error' in rust),row
     if 'error' not in rust:assert rust=={'code':native['status'],'output':native_output if mode!='write' else []},row
     assert body.read_bytes()==b'one\ntwo\n'
     print('shellredir',repr(redirect),mode,'matched',flush=True)
print('Shell redirection: argv/stdio/bytes/status/errors matched',len(rows))
