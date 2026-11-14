#!/usr/bin/env python3
"""filenameの診断を残したedit/read/write/filterをNativeの実I/Oと比較する。"""
import json,os,shutil,subprocess,tempfile
from pathlib import Path
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
driver=str(Path('target/debug/examples/ex-driver').resolve());output=Path('/tmp/rust-vim-filename-diagnostics.json');rows=[];failures=[]
names=['foo.foo.txt','two foo words.txt','日本.foo.txt']
tokens=[r'%:s/\(/X/',r'%:s/foo/X/:s/\(/Y/',r'%:s/foo/X/:s/\(/Y/:p:t',r'%:s/[z-a]/X/','%:s日foo日X日','%:séfooéXé']
for name in names:
 for operation in ['edit','read','write!','filter','filter-7']:
  for token in tokens:
   with tempfile.TemporaryDirectory(prefix='rust-vim-filename-diagnostics-') as directory:
    root=Path(directory);child=root/'child.py';child_state=root/'child.json'
    child.write_text('import os,json,sys\nfrom pathlib import Path\ndata=sys.stdin.buffer.read()\nPath("child.json").write_text(json.dumps({"args":[list(os.fsencode(a)) for a in sys.argv[1:]],"input":list(data)}))\nsys.stdout.buffer.write(b"FILTERED\\n")\n')
    if operation=='filter-7':child.write_text(child.read_text()+'raise SystemExit(7)\n')
    initial={name:b'body\nsecond\n',name.replace('foo','X',1):b'loaded\n',name+':s日foo日X日':b'unicode\n',name+':séfooéXé':b'accent\n'}
    for path,data in initial.items():(root/path).write_bytes(data)
    command=('%!/usr/bin/python3 '+str(child)+' '+token+':S') if operation.startswith('filter') else operation+' '+token
    (root/'commands').write_text("call cursor(1,1)\nlet v:errmsg=''\nredir => report\nsilent! unsilent "+command+"\nredir END\ncall writefile([json_encode({'error':v:errmsg,'output':report,'name':bufname('%'),'text':join(getline(1,'$'),\"\\n\"),'cursor':getpos('.')[1:2]})],'native.json')\nqa!\n")
    proc=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','--not-a-term','-S','commands','--',name],cwd=root,stdin=subprocess.DEVNULL,capture_output=True,timeout=10)
    native=json.loads((root/'native.json').read_text());native_files={path:list((root/path).read_bytes()) for path in initial};native_child=json.loads(child_state.read_text()) if child_state.exists() else None
    child_state.unlink(missing_ok=True)
    for path,data in initial.items():(root/path).write_bytes(data)
    (root/'program.json').write_text(json.dumps({'commands':[command],'observe_message':True}))
    actual=json.loads(subprocess.check_output([driver,name,str(root/'program.json'),'--commands'],cwd=root,text=True,timeout=10));rust_files={path:list((root/path).read_bytes()) for path in initial};rust_child=json.loads(child_state.read_text()) if child_state.exists() else None
    expected_message = ('括弧が閉じられていません (位置2)' if native['error'].startswith('E54:') else '文字クラスの範囲が逆です (位置5)') if native['error'] else (native['output'].splitlines()[-1] if operation in ['edit','write!'] else 'shell returned 7' if operation=='filter-7' else None)
    assert not native['error'] or native['error'].startswith(('E54:','E944:')),native
    row={'name':name,'operation':operation,'token':token,'native':native,'native_exit':proc.returncode,'rust':actual,'native_files':native_files,'rust_files':rust_files,'native_child':native_child,'rust_child':rust_child};rows.append(row)
    if proc.returncode!=0 or native['name']!=actual['registers']['%'][0] or native['text']!=actual['text'] or native['cursor']!=actual['cursor'] or actual['message']!=expected_message or native_files!=rust_files or native_child!=rust_child:failures.append(len(rows)-1)
    output.write_text(json.dumps({'observations':rows,'failures':failures},ensure_ascii=False,indent=2))
   print('filename diagnostics',len(rows),'failures',len(failures),flush=True)
assert len(rows)==90 and not failures,failures
print('Filename diagnostics: Native/Root names, text, cursor, errors, all file bytes and filter child matched',len(rows))
