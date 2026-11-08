#!/usr/bin/env python3
"""文字列置換後のfilename修飾子をNativeの実shell argvへ比較する。"""
import json,os,shutil,subprocess,tempfile
from pathlib import Path
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
driver=str(Path('target/debug/examples/ex-driver').resolve());output=Path(os.environ.get('RV_SHELL_SUBSTITUTION_OBSERVATIONS','/tmp/rust-vim-shell-substitution.json'));rows=[];failures=[]
names=['foo.foo.tar.gz','two foo words.txt','日本.foo','line\nfoo.txt',os.fsdecode(b'\xff.foo'),os.fsdecode(b'A\xc0\x80B.txt')]
cases=['%:s/foo/X/','%:gs/foo/X/','%:s/FOO/X/','%:s/foo/日本/:t','%:s/foo/X/:s/X/Y/','%:s/foo/X/:p:h','%:s/foo/X/:p:h:S','%:s/foo/X/:r:e','%:r:s/foo/X/:e','%:gs/o/O/:s/O/o/','%:s/foo/~&/','%:s/foo/\\u&/','%:s/./X/','%:s/[^\\n]/X/','%:s/[\\n]/X/','%:s/\\n/X/','%:s/^/X/','%:s/$/X/','%:s//X/','%:gs//X/','%:s/missing//:p:h','%:s/foo/X/:p:h %:gs/o/O/:p:t:S','%:s/foo/X','%:s/foo','%:s#foo#X#:t','%:s/$/X/:p:t','%:gs/$/X/']
cases += [r'%:s/\(/X/',r'%:s/[z-a]/X/',r'%:s/\%Q/X/',r'%:s/foo/X/:s/\(/Y/',r'%:s/foo/X/:s/\(/Y/:p:t',r'%:s/\(/X/:s/foo/Y/',r'%:s/\(/X/ %:s/[z-a]/X/:p:t','%:s日foo日X日','%:séfooéXé','%:gs😀foo😀X😀',r'%:s/\zQ/X/',r'%:s/a\@Q/X/']
with tempfile.TemporaryDirectory(prefix='rust-vim-shell-substitution-') as directory:
 root=Path(directory);wrapper=root/'capture-sh';wrapper.write_text('#!/bin/sh\nprintf \'%s\\0\' "$@" > argv\n');wrapper.chmod(0o755)
 for name in names:
  (root/name).write_text('body\n')
  for ignore in [False,True]:
   for token in cases:
    (root/'argv').unlink(missing_ok=True)
    setup='set shell='+str(wrapper)+'\nset '+('' if ignore else 'no')+'ignorecase smartcase\n'
    (root/'commands.vim').write_text(setup+"let v:errmsg=''\nsilent! !printf "+token+"\ncall writefile([json_encode(v:errmsg)],'error.json')\nqa!\n")
    p=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','commands.vim','--',name],cwd=root,stdin=subprocess.DEVNULL,capture_output=True,timeout=10)
    def argv():return [list(v) for v in (root/'argv').read_bytes().split(b'\0')[:-1]] if (root/'argv').exists() else None
    row={'name_bytes':list(os.fsencode(name)),'ignorecase':ignore,'token':token,'native_argv':argv(),'native_error':json.loads((root/'error.json').read_text()),'native_exit':p.returncode}
    (root/'argv').unlink(missing_ok=True)
    (root/'program.json').write_text(json.dumps({'commands':['set shell='+str(wrapper),'set '+('' if ignore else 'no')+'ignorecase smartcase','!printf '+token],'observe_message':True}))
    result=json.loads(subprocess.check_output([driver,name,str(root/'program.json'),'--commands'],cwd=root,text=True,timeout=10))
    row.update(rust_argv=argv(),rust_message=result['message'],rust_state=result);rows.append(row)
    if row['native_exit']!=0 or row['native_argv']!=row['rust_argv'] or bool(row['native_error'])!=bool(row['rust_message']) or result['text']!='body':failures.append(len(rows)-1)
    output.write_text(json.dumps({'observations':rows,'failures':failures},ensure_ascii=True,indent=2))
   print('shell substitution',len(rows),'failures',len(failures),flush=True)
assert len(rows)==468 and not failures,failures
print('Shell filename substitution: Native/Root complete argv, errors and text matched',len(rows))
