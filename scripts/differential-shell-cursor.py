#!/usr/bin/env python3
"""カーソル下の語・ファイル名の既定文字境界をNativeと比較する。"""
import json,subprocess,tempfile
from pathlib import Path
import os,shutil
vim=shutil.which('vim');observations=[]
assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
driver=str(Path('target/debug/examples/ex-driver').resolve())
output=Path(os.environ.get('RV_SHELL_CURSOR_OBSERVATIONS','/tmp/rust-vim-shell-cursor-argv.json'))
texts=['日本foo','foo日本','!!!','.. foo','foo ..','abc_δx','   ???','foo:bar.txt','/tmp/name.txt,','file..','http://example.com:80?q=x&y=z',r'foo\ bar.txt']
with tempfile.TemporaryDirectory(prefix='rust-vim-shell-cursor-native-') as directory:
 root=Path(directory);wrapper=root/'capture-sh';wrapper.write_text('#!/bin/sh\nprintf \'%s\\0\' "$@" > argv\n');wrapper.chmod(0o755)
 for text in texts:
  for token in ['<cword>','<cWORD>','<cfile>']:
   (root/'input').write_text(text+'\n');(root/'argv').unlink(missing_ok=True)
   (root/'probe.vim').write_text('set shell='+str(wrapper)+'\nedit input\nlet v:errmsg=""\nsilent! !echo '+token+'\ncall writefile([json_encode(v:errmsg)],"error.json")\nqa!\n')
   result=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe.vim'],cwd=root,stdin=subprocess.DEVNULL,capture_output=True,timeout=10)
   item=({'text':text,'token':token,'argv':[list(arg) for arg in (root/'argv').read_bytes().split(b'\0')[:-1]] if (root/'argv').exists() else None,'error':json.loads((root/'error.json').read_text()),'exit':result.returncode})
   (root/'argv').unlink(missing_ok=True)
   (root/'program.json').write_text(json.dumps({'commands':['set shell='+str(wrapper),'!echo '+token],'setup_as_keys':True,'observe_message':True}))
   actual=json.loads(subprocess.check_output([driver,str(root/'input'),str(root/'program.json'),'--commands'],cwd=root,text=True,timeout=10))
   item['rust_argv']=[list(arg) for arg in (root/'argv').read_bytes().split(b'\0')[:-1]] if (root/'argv').exists() else None
   item['rust_message']=actual['message'];item['rust_state']=actual;observations.append(item);output.write_text(json.dumps(observations,ensure_ascii=False,indent=2))
   assert item['argv']==item['rust_argv'] and bool(item['error'])==bool(item['rust_message']),item
   assert actual['text']==text,item
print('Shell cursor: complete Native/Root argv and error presence matched',len(observations))
