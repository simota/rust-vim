#!/usr/bin/env python3
"""無名/存在しないbuffer、legacy拡張子、修飾子順序をNativeの全argvへ比較する。"""
import json,os,shutil,subprocess,tempfile
from pathlib import Path
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
driver=str(Path('target/debug/examples/ex-driver').resolve());output=Path(os.environ.get('RV_SHELL_NAME_VALIDITY_OBSERVATIONS','/tmp/rust-vim-shell-name-validity.json'));rows=[];failures=[]
names=['','plain.txt','two !words.tar.gz','.hidden','dir.name/archive.part.gz']
cases=['%','%:p','%:h','%:p:h','%:p:h:h','%:p:8:h','%:p:.:h','%:h:p','%:p:t:h','%<','%<:p','%<:h','%:h:8:t','%:h:8:8:t','%:h:8:S','#','#0','#1','#1:p:h','#999:p:h','#<','#<0','#<1','%:p:h:S','%:p:h #1:p:h']
def escape(value):return ''.join('\\'+c if c.isspace() or c in "\\|\"'%#*?[$`{!<" else c for c in value)
with tempfile.TemporaryDirectory(prefix='rust-vim-shell-name-validity-') as directory:
 root=Path(directory);wrapper=root/'capture-sh';wrapper.write_text('#!/bin/sh\nprintf \'%s\\0\' "$@" > argv\n');wrapper.chmod(0o755);(root/'alternate.txt').write_text('alternate\n')
 for alternate in [False,True]:
  for name in names:
   if alternate and not name:continue
   if name:(root/name).parent.mkdir(parents=True,exist_ok=True);(root/name).write_text('body\n')
   for token in cases:
    (root/'argv').unlink(missing_ok=True)
    setup=('edit alternate.txt\n' if alternate else '')+("execute 'edit ' . fnameescape('"+name.replace("'","''")+"')\n" if name else '')
    (root/'commands.vim').write_text('set shell='+str(wrapper)+'\n'+setup+"let v:errmsg=''\nsilent! !printf "+token+"\ncall writefile([json_encode(v:errmsg)],'error.json')\nqa!\n")
    p=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','commands.vim'],cwd=root,stdin=subprocess.DEVNULL,capture_output=True,timeout=10)
    argv=lambda:[list(v) for v in (root/'argv').read_bytes().split(b'\0')[:-1]] if (root/'argv').exists() else None
    row={'name':name,'alternate':alternate,'token':token,'native_argv':argv(),'native_error':json.loads((root/'error.json').read_text()),'native_exit':p.returncode}
    (root/'argv').unlink(missing_ok=True)
    commands=['set shell='+str(wrapper)]+(['edit alternate.txt'] if alternate else [])+(['edit '+escape(name)] if name else [])+['!printf '+token]
    (root/'program.json').write_text(json.dumps({'commands':commands,'setup_as_keys':True,'observe_message':True}))
    result=json.loads(subprocess.check_output([driver,'',str(root/'program.json'),'--commands'],cwd=root,text=True,timeout=10))
    row.update(rust_argv=argv(),rust_message=result['message'],rust_state=result);rows.append(row)
    if row['native_exit']!=0 or row['native_argv']!=row['rust_argv'] or bool(row['native_error'])!=bool(row['rust_message']) or result['text']!=('body' if name else ''):failures.append({'case':len(rows)-1,'name':name,'alternate':alternate,'token':token,'argv':row['native_argv']==row['rust_argv'],'error':bool(row['native_error'])==bool(row['rust_message']),'text':result['text']})
    output.write_text(json.dumps({'observations':rows,'failures':failures},ensure_ascii=False,indent=2))
    if len(rows)%25==0:print('shell name validity',len(rows),'failures',len(failures),flush=True)
assert len(rows)==225 and not failures,failures
print('Shell name validity: Native/Root argv, errors and unchanged text matched',len(rows))
