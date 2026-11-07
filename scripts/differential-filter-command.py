#!/usr/bin/env python3
"""Nativeのfilter一時ファイルとRoot実行のbyte境界を比較する。"""
import json,os,subprocess,tempfile
from pathlib import Path
import shutil,re
vim=shutil.which('vim');observations=[]
assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
driver=str(Path('target/debug/examples/filter-command-driver').resolve())
output=Path(os.environ.get('RV_FILTER_COMMAND_OBSERVATIONS','/tmp/rust-vim-filter-command-native.json'))
with tempfile.TemporaryDirectory(prefix='rust-vim-filter-native-') as directory:
 root=Path(directory)
 wrapper=root/'capture-sh';wrapper.write_text('#!/usr/bin/python3\nimport sys,subprocess,re,json\nfrom pathlib import Path\nPath("argv").write_text(json.dumps(sys.argv[1:]))\nresult=subprocess.run(["/bin/sh",*sys.argv[1:]])\npaths=re.search(r" < (\\S+?)\\s*>\\s*(\\S+) 2>&1$",sys.argv[-1])\nif paths and Path(paths[2]).exists():Path("output").write_bytes(Path(paths[2]).read_bytes())\nraise SystemExit(result.returncode)\n');wrapper.chmod(0o700)
 child=root/'child.py';child.write_text('import sys,os,json,stat\nfrom pathlib import Path\ninput=sys.stdin.buffer.read()\nPath("input-state").write_text(json.dumps({"input":list(input),"tty":[os.isatty(i) for i in range(3)],"regular":[stat.S_ISREG(os.fstat(i).st_mode) for i in range(3)]}))\nmode=sys.argv[1]\nif mode=="copy":sys.stdout.buffer.write(input)\nelse:\n sys.stdout.buffer.write(b"out\\n");sys.stdout.flush();sys.stderr.buffer.write(b"err\\n");sys.stderr.flush()\nif mode=="exit7":raise SystemExit(7)\n')
 for initial in [b'one\ntwo\n',b'one\ntwo',b'',b'\n',b'one\r\ntwo\r\n',b'\xff\0A\n','日本Ω\n'.encode()]:
  for mode in ['copy','stderr','exit7']:
   for name in ['argv','output','input-state']:(root/name).unlink(missing_ok=True)
   (root/'body').write_bytes(initial)
   script='set shell='+str(wrapper)+'\nedit body\nsilent! %!/usr/bin/python3 '+str(child)+' '+mode+'\ncall writefile([json_encode({"lines":getline(1,"$"),"eol":&eol,"ff":&ff,"error":v:errmsg,"shell_error":v:shell_error})],"state")\nqa!\n'
   (root/'probe.vim').write_text(script)
   proc=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe.vim'],cwd=root,stdin=subprocess.DEVNULL,capture_output=True,timeout=10)
   item={'initial':list(initial),'mode':mode,'argv':json.loads((root/'argv').read_text()),'input_state':json.loads((root/'input-state').read_text()),'output':list((root/'output').read_bytes()),'buffer':json.loads((root/'state').read_text()),'exit':proc.returncode};
   native_paths=re.search(r' < (\S+?)\s*>\s*(\S+) 2>&1$',item['argv'][-1]);assert native_paths
   expected=initial if not initial or initial.endswith(b'\n') else initial+b'\n'
   assert bytes(item['input_state']['input'])==expected and item['input_state']['tty']==[False]*3 and item['input_state']['regular']==[True]*3,item
   for name in ['argv','output','input-state']:(root/name).unlink(missing_ok=True)
   command='/usr/bin/python3 '+str(child)+' '+mode
   request={'shell':list(os.fsencode(wrapper)),'flag':list(b'-c'),'quote':[],'escape':[],'shellquote':[],'script':list(command.encode()),'cwd':str(root),'input':list(expected)}
   actual=json.loads(subprocess.check_output([driver],input=json.dumps(request),text=True,timeout=10))
   item['rust']=actual;item['rust_argv']=json.loads((root/'argv').read_text());item['rust_input_state']=json.loads((root/'input-state').read_text())
   rust_paths=re.search(r' < (\S+?)\s*>\s*(\S+) 2>&1$',item['rust_argv'][-1]);assert rust_paths
   def normalized(args,paths):return args[:-1]+[args[-1].replace(paths[1],'<INPUT>').replace(paths[2],'<OUTPUT>')]
   item['native_normalized_argv']=normalized(item['argv'],native_paths);item['rust_normalized_argv']=normalized(item['rust_argv'],rust_paths)
   item['native_files_removed']=all(not Path(path).exists() for path in native_paths.groups());item['rust_files_and_directory_removed']=all(not Path(path).exists() and not Path(path).parent.exists() for path in rust_paths.groups())
   observations.append(item);output.write_text(json.dumps(observations,indent=2))
   assert item['native_normalized_argv']==item['rust_normalized_argv'] and item['input_state']==item['rust_input_state'],item
   assert actual=={'code':item['buffer']['shell_error'],'output':item['output']},item
   assert item['native_files_removed'] and item['rust_files_and_directory_removed'],item

print('External filter: complete argv/input/output/stdio/status/cleanup matched',len(observations))
