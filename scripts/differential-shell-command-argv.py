#!/usr/bin/env python3
""":!のshell/shcf/shq/sxq/sxeから作られた実argvを固定Vimへ照合する。"""
import json,os,shutil,subprocess,tempfile
from pathlib import Path
assert subprocess.check_output([shutil.which('vim'),'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
# programの引用、空引数、raw bytes、shellquote→shellxquoteの順序を独立に比較する。
cases=[
 (b'',b'-c',b'',b'',b'',b'echo alpha | cat'),
 (b' -e',b'-c',b'',b'',b'',b'echo x'),
 (b' "a b" ""',b'-c',b'',b'',b'',b'echo x'),
 (b" 'a b'",b'-c',b'',b'',b'',b'echo x'),
 (b' a\\ b',b'-c',b'',b'',b'',b'echo x'),
 (b' "unfinished arg',b'-c',b'',b'',b'',b'echo x'),
 (b'',b' -c  -x',b'',b'',b'',b'echo x'),
 (b'',b'',b'',b'',b'',b'echo x'),
 (b'',b'-c\t-x',b'',b'',b'',b'echo x'),
 (b'',b'-c',b'',b'',b"'",b'echo x'),
 (b'',b'-c',b"'",b'',b'"',b'echo x'),
 (b'',b'-c',b'(',b"'x",b"'",b'echo x'),
 (b'',b'-c',b'"(',b"'x",b"'",b'echo x'),
 (b'',b'-c',b'(abc',b'()',b'',b'echo (x)'),
 (b' "a \xfe"',b'-\xfc',b'(',b'\xff',b'',b'echo \xff'),
 (b'',b'-c',b'(', 'é'.encode(),b'', 'echo é'.encode()),
 (b'',b'-c',b'(', 'ÿ'.encode(),b'', b'echo \xff'),
]
observations=[];output=Path(os.environ.get('RV_SHELL_COMMAND_ARGV_OBSERVATIONS','/tmp/rust-vim-shell-command-argv.json'))
def quote(value):return b"'"+value.replace(b"'",b"''")+b"'"
for index,(extra,flag,xquote,xescape,shellquote,command) in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-shell-command-native-') as directory:
  root=Path(directory);logger=root/'shell with space';capture=root/'argv.json';script=root/'source.vim'
  logger.write_text('#!/usr/bin/python3\nimport sys,os,json\nfrom pathlib import Path\nPath('+repr(str(capture))+').write_text(json.dumps({"argv":[list(os.fsencode(arg)) for arg in sys.argv],"cwd":list(os.fsencode(os.getcwd()))}))\n');logger.chmod(0o700)
  program=b'"'+os.fsencode(logger)+b'"'+extra
  setup=b'\n'.join(b'let &'+name+b'='+quote(value) for name,value in [(b'shell',program),(b'shcf',flag),(b'shq',shellquote),(b'sxq',xquote),(b'sxe',xescape)])
  script.write_bytes(setup+b'\n!'+command+b'\nqa!\n')
  result=subprocess.run([shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(script)],cwd=root,capture_output=True,timeout=10)
  assert result.returncode==0 and capture.exists(),(index,result.returncode,result.stderr)
  native=json.loads(capture.read_text());request={'shell':list(program),'flag':list(flag),'quote':list(xquote),'escape':list(xescape),'shellquote':list(shellquote),'script':list(command),'cwd':str(root)}
  rust=json.loads(subprocess.check_output([str(Path('target/debug/examples/shell-command-driver').resolve())],input=json.dumps(request),text=True,timeout=10))
  item={'case':index,'input':request,'native':native,'rust':rust,'native_exit':result.returncode};observations.append(item);output.write_text(json.dumps(observations,ensure_ascii=False));assert native==rust,item
  print('shell command argv',index,'matched',flush=True)
assert len(observations)==17
print('external shell: 17 complete native argv/cwd matched')
