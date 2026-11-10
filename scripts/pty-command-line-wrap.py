#!/usr/bin/env python3
"""長いEx入力の元の再現を、画面・取消・保存・端末復元まで比較する。"""
from pathlib import Path
import importlib.util,json
p=Path(__file__).with_name('pty-global-read-report.py');spec=importlib.util.spec_from_file_location('report',p);r=importlib.util.module_from_spec(spec);spec.loader.exec_module(r)
r.OTHER=b'unused\n';ROOT=r.ROOT;r.ROOT=ROOT/'target/command-line-wrap-observer';(r.ROOT/'target').mkdir(parents=True,exist_ok=True)
case=('long-ex-command',r.TEXT,b':set noro\r',b':set '+b' '*80+b'report=2',False)
rows={}
for key,native in [('native',True),('rust',False)]:
 rows[key]=r.observe(case,b'',native,following=[b'\x03',b'\x0c'])
 ROOT.joinpath('target/command-line-wrap-pty.json').write_text(json.dumps(rows))
 assert bytes(rows[key]['saved'])==r.TEXT and bytes(rows[key]['source'])==r.TEXT
 assert rows[key]['exit']==0 and rows[key]['restored']
differences=[k for k in ['saved','source','exit','restored','post','acknowledged','following'] if rows['native'][k]!=rows['rust'][k]]
ROOT.joinpath('target/command-line-wrap-pty.json').write_text(json.dumps({**rows,'differences':differences}))
print(differences,flush=True)
assert not differences
print('Command line wrap: original Main/Native PTY pair matched',flush=True)

observations=[]
def ack(screen):return b'\r' if any('Press ENTER' in line for line in screen['rows']) else b''
fixtures=[(f'len{size}',b':'+b'x'*(size-1),[b'\x03',b'\x0c']) for size in [79,80,81,93,159,160]]
fixtures += [
 ('shrink',b':'+b'x'*85,[b'\x08'*10,b'Y',b'\x03',b'\x0c']),
 ('edit',b':'+b'x'*85,[b'\x1bOD'*10,b'Y',b'\x03',b'\x0c']),
 ('success',b':set '+b' '*80+b'report=2\r',[b'\x0c']),
 *[(f'message-{n}-{end.decode()}',b':set '+b' '*n+end+b'\r',[ack,b'\x0c']) for n in [80,170,250] for end in [b'report?',b'zzz']],
 ('wide',(':'+('界'*41)).encode(),[b'\x03',b'\x0c']),
 ('combining',(':'+('e\u0301'*81)).encode(),[b'\x03',b'\x0c']),
]
for name,command,following in fixtures:
 result={'label':name}
 for key,native in [('native',True),('rust',False)]:
  result[key]=r.observe((name,r.TEXT,b':set noro\r',command,False),b'',native,following=following)
  assert bytes(result[key]['saved'])==r.TEXT and bytes(result[key]['source'])==r.TEXT
 result['differences']=[key for key in ['saved','source','exit','restored','post','acknowledged','following'] if result['native'][key]!=result['rust'][key]]
 observations.append(result);ROOT.joinpath('target/command-line-wrap-cases-pty.json').write_text(json.dumps({'observations':observations}))
 print(name,result['differences'],flush=True)
assert len(observations)==17
assert not any(row['differences'] for row in observations)
print('Command line wrap: original1 and 17 Main/Native PTY pairs matched',flush=True)

extra_fixtures=[
 ('wide-bs',b'',(':'+('界'*40)).encode(),[b'\x08',b'\x03',b'\x0c']),
 ('combining-bs',b'',(':'+('e\u0301'*81)).encode(),[b'\x08',b'\x03',b'\x0c']),
 ('leading-combining',b'',(':'+'\u0301'+'x'*80).encode(),[b'\x03',b'\x0c']),
 ('screen-cap',b'',b':'+b'x'*2000,[b'\x08',b'\x03',b'\x0c']),
 ('cap-left',b'',b':'+b'x'*2000,[b'\x1bOD'*100,b'\x03',b'\x0c']),
 ('history',b'',b':'+b'x'*85,[b'\x03',b':',b'\x10',b'\x08'*10,b'\x03',b'\x0c']),
 ('silent',b':nmap <silent> W :set '+b' '*80+b'report=\r',b'W',[b'2',b'\r',b'\x0c']),
]
extra=[]
for name,prelude,command,following in extra_fixtures:
 result={'label':name}
 ready=(lambda screen:screen['rows'][0].startswith(':') and screen['cursor']==[79,23]) if name in ['screen-cap','cap-left'] else None
 for key,native in [('native',True),('rust',False)]:
  result[key]=r.observe((name,r.TEXT,b':set noro\r'+prelude,command,False),b'',native,following=following,ready=ready)
  assert bytes(result[key]['saved'])==r.TEXT and bytes(result[key]['source'])==r.TEXT
 result['differences']=[key for key in ['saved','source','exit','restored','post','acknowledged','following'] if result['native'][key]!=result['rust'][key]]
 extra.append(result);ROOT.joinpath('target/command-line-wrap-extra-pty.json').write_text(json.dumps({'observations':extra}))
 print(name,result['differences'],flush=True)
assert len(extra)==7
assert not any(row['differences'] for row in extra)
print('Command line wrap: original18 and extra7 Main/Native PTY pairs matched',flush=True)

output_fixtures=[
 ('short-option',b':set zzz\r',r.TEXT),
 ('short-command',b':zzz\r',r.TEXT),
 ('print',b':'+b' '*170+b'1p\r',r.TEXT),
 ('read',b':read '+b' '*170+b'<other>\r',b'abcdef\n'+r.OTHER+b'next\nlast\n'),
 ('unknown-command',b':'+b' '*170+b'zzz\r',r.TEXT),
]
outputs=[]
for name,command,expected in output_fixtures:
 result={'label':name}
 for key,native in [('native',True),('rust',False)]:
  result[key]=r.observe((name,r.TEXT,b':set noro\r',command,False),b'',native,following=[ack,b'\x0c'])
 result['differences']=[key for key in ['saved','source','exit','restored','post','acknowledged','following'] if result['native'][key]!=result['rust'][key]]
 outputs.append(result);ROOT.joinpath('target/command-line-wrap-output-pty.json').write_text(json.dumps({'observations':outputs}))
 for key in ['native','rust']:
  assert bytes(result[key]['saved'])==expected and bytes(result[key]['source'])==r.TEXT
 print(name,result['differences'],flush=True)
assert len(outputs)==5
assert not any(row['differences'] for row in outputs)
print('Command line wrap: original25 and output5 Main/Native PTY pairs matched',flush=True)
