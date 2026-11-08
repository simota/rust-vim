#!/usr/bin/env python3
"""通常editのfilename置換を全状態と実file bytesでNativeへ比較する。"""
import json,subprocess,tempfile
from pathlib import Path
from differential import vim_state
rows=[]
output=Path('/tmp/rust-vim-edit-substitution.json')
for initial in ['body','日本\nsecond','']:
 for token in ['%:s/input/other/','%:s/input/日本/','%:s/input/other/:p','%:s/input/other/:p:h:t','%:s/input/other/:s/other/日本/','%:gs/i/I/:s/vIm-Input/other/']:
  for tail in ['',':e #\r']:
   with tempfile.TemporaryDirectory(prefix='rust-vim-edit-substitution-') as directory:
    root=Path(directory)
    for name in ['other','日本',root.name,'vIm-Input']:(root/name).write_text('target '+name+'\n')
    keys=':edit '+token+'\r'+tail
    expected=vim_state(initial,keys,root,observed_registers='.:/%#',observed_marks="ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.'`\"<>")
    files={p.name:p.read_bytes() for p in root.iterdir() if p.is_file() and p.name in ['vim-input','other','日本',root.name,'vIm-Input']}
    (root/'vim-input').write_text(initial+('\n' if initial else ''));(root/'keys').write_text(keys)
    actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(root/'vim-input'),str(root/'keys')],text=True,timeout=10))
    actual_files={p.name:p.read_bytes() for p in root.iterdir() if p.is_file() and p.name in files}
    row={'initial':initial,'keys':keys,'native':expected,'rust':actual,'matched':actual==expected and actual_files==files};rows.append(row)
    output.write_text(json.dumps(rows,ensure_ascii=False,indent=2))
    assert row['matched'],row
print('Edit filename substitution: complete states and file bytes matched',len(rows))
