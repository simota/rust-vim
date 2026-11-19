#!/usr/bin/env python3
"""外部:!の名前展開と修飾子をNative argvへ比較する。"""
import json,os,subprocess,tempfile
from pathlib import Path
import shutil
vim=shutil.which('vim')
assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
driver=str(Path('target/debug/examples/ex-driver').resolve())
output=Path(os.environ.get('RV_SHELL_FILENAME_OBSERVATIONS','/tmp/rust-vim-shell-filename-argv.json'))
observations=[]
cases=['printf %','printf "%"','printf %:p','printf %:h','printf %:t','printf %:r','printf %:e','printf %:S','printf %:p:S',r'printf \%',r'printf \\%',r'printf \\\%','printf #','printf #0','printf #1','printf #2','printf % #','printf <cfile>','printf <cword>','printf <afile>',r'printf \<cfile>','printf %:notamod']
with tempfile.TemporaryDirectory(prefix='rust-vim-shell-filename-native-') as directory:
 root=Path(directory);wrapper=root/'capture-sh'
 # Loading an unresolved ~user may call the shell for globbing during setup.
 # Capture the :! command separately from those calls.
 wrapper.write_text("""#!/bin/sh
case "$2" in
    'printf '*) printf '%s\\0' "$@" > argv ;;
    *) printf '%s\\0' "$@" > setup-argv ;;
esac
""")
 wrapper.chmod(0o755)
 def quote(value):return "'"+value.replace("'","''")+"'"
 for name in ['plain.txt','two words.txt','bang!name.txt','符号#%.tar.gz',
              '~__rust_vim_nonexistent_login_for_filename_modifier_test__.txt']:
  (root/name).write_text('foo/path.txt word\n');(root/'alternate.txt').write_text('alternate\n')
  for command in cases:
   (root/'argv').unlink(missing_ok=True)
   script=("set shell="+str(wrapper)+"\nedit alternate.txt\nexecute 'edit ' . fnameescape("+quote(name)+")\nlet v:errmsg=''\nsilent! !"+command+"\ncall writefile([json_encode(v:errmsg)],'error.json')\nqa!\n")
   (root/'commands.vim').write_text(script)
   p=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','commands.vim'],cwd=root,stdin=subprocess.DEVNULL,capture_output=True,timeout=10)
   item={'name':name,'command':command,'argv':[list(value) for value in (root/'argv').read_bytes().split(b'\0')[:-1]] if (root/'argv').exists() else None,'error':json.loads((root/'error.json').read_text()),'exit':p.returncode}
   if (root/'argv').exists():(root/'argv').unlink()
   def escape(value):return ''.join('\\'+c if c.isspace() or c in "\\|\"'%#*?[$`{!<" else c for c in value)
   program={'commands':['set shell='+str(wrapper),'edit '+escape(name),'!'+command],'setup_as_keys':True,'observe_message':True}
   (root/'program.json').write_text(json.dumps(program))
   result=json.loads(subprocess.check_output([driver,str(root/'alternate.txt'),str(root/'program.json'),'--commands'],cwd=root,text=True,timeout=10))
   item['rust_argv']=[list(value) for value in (root/'argv').read_bytes().split(b'\0')[:-1]] if (root/'argv').exists() else None
   item['rust_message']=result['message'];item['rust_state']=result;observations.append(item);output.write_text(json.dumps(observations,ensure_ascii=False,indent=2))
   assert item['argv']==item['rust_argv'] and bool(item['error'])==bool(item['rust_message']),item
   assert result['text']=='foo/path.txt word',item

print('Shell filenames: complete Native/Root argv and error presence matched',len(observations))
