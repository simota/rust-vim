#!/usr/bin/env python3
"""生成mapping待機中のSIGINTを全位相・macro保存・履歴まで比較する。"""
from pathlib import Path
import importlib.util,json,signal,time
p=Path('scripts/pty-global-read-report.py').resolve();spec=importlib.util.spec_from_file_location('report',p);r=importlib.util.module_from_spec(spec);spec.loader.exec_module(r)
r.OTHER=b'unused\n';ROOT=r.ROOT
r.ROOT=r.ROOT/'target/generated-sigint-observer';(r.ROOT/'target').mkdir(parents=True,exist_ok=True)
def pause(_):time.sleep(1.1);return b''
rows=[]
for fixture in [
 ('insert-count',b':imap Q Z\r:imap ZX M\r',b'3iAQ',[]),
 ('insert-record',b':imap Q Z\r:imap ZX M\rqa',b'3iAQ',[b'q',b'"ap']),
 ('command',b':cmap Q Z\r:cmap ZX M\r',b':set reQ',[b':',b'\x10',b'\x03']),
 ('generated-command',b':cmap Q Z\r:cmap ZX M\r:nmap W :set reQ\r',b'W',[b':',b'\x10',b'\x03']),
 ('insert-timeout',b':imap Q Z\r:imap ZX M\r',b'3iAQ',[],1000),
 ('command-timeout',b':cmap Q Z\r:cmap ZX M\r',b':set reQ',[],1000),
 ('insert-escape-mapped',b':imap Q Z\r:imap ZX M\r:imap <Esc> K\r:imap <C-C> C\r',b'3iAQ',[]),
 ('command-escape-mapped',b':cmap Q Z\r:cmap ZX M\r:cmap <Esc> K\r:cmap <C-C> C\r',b':set reQ',[]),
 ('insert-duplicate',b':imap Q Z\r:imap ZX M\r',b'3iAQ',[]),
 ('command-duplicate',b':cmap Q Z\r:cmap ZX M\r',b':set reQ',[]),
 ('insert-decoder-escape',b'',b'iA\x1b',[]),
 ('normal-decoder-partial',b'',b'l\x1b[',[]),
 ('insert-decoder-timeout',b'',b'iA\x1b',[],2000),
 ('normal-decoder-timeout',b'',b'l\x1b[',[],2000),
 ('insert-unicode-prefix',':imap Q é\r:imap éX M\r'.encode(),b'3iAQ',[]),
 ('command-unicode-prefix',':cmap Q é\r:cmap éX M\r'.encode(),b':set reQ',[]),
 ('command-record',b':cmap Q Z\r:cmap ZX M\rqa',b':set reQ',[b'q',b'"ap']),
 ('insert-control-prefix',b':imap Q <C-A>\r:imap <C-A>X M\r',b'3iAQ',[]),
 ('command-control-prefix',b':cmap Q <C-A>\r:cmap <C-A>X M\r',b':set reQ',[]),
 ('command-tab-prefix',b':cmap Q <Tab>\r:cmap <Tab>X M\r',b':set reQ',[]),
 ('decoder-empty-insert',b'',b'i\x1b',[]),
 ('insert-decoder-split',b'',b'iA',[],6000,[b'\x1b']),
]:
 name,pre,cmd,tail=fixture[:4]
 timeout=fixture[4] if len(fixture)>4 else 6000
 row={'label':name}
 for key,native in [('native',True),('rust',False)]:
  row[key]=r.observe((name,r.TEXT,f':set noro timeoutlen={timeout}\r'.encode()+pre,cmd,False),b'',native,following=(fixture[5] if len(fixture)>5 else [])+[int(signal.SIGINT)]*(2 if name.endswith('duplicate') else 1)+([pause] if name.endswith('timeout') else [])+[b'j',b'\x0c']+tail)
  print(name,key,bytes(row[key]['saved']),[(x['screen']['cursor'],x['screen']['rows'][0],x['screen']['rows'][-1]) for x in row[key]['following']],flush=True)
 expected=(b'a:set reQ\x1b\x03\x0c'+r.TEXT[1:] if name=='command-record' else b'A3iAQ\x1b\x03\x0c'+r.TEXT if name=='insert-record' else b'A'+r.TEXT if name.startswith('insert') else r.TEXT)
 row['differences']=[k for k in ['saved','source','exit','restored','post','acknowledged','following'] if row['native'][k]!=row['rust'][k]]
 rows.append(row);ROOT.joinpath('target/generated-sigint-pty.json').write_text(json.dumps(rows))
 assert bytes(row['native']['saved'])==expected
assert len(rows)==22
assert not any(x['differences'] for x in rows)
print('Generated SIGINT: 22 Main/Native PTY pairs matched',flush=True)
