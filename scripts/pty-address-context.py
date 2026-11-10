#!/usr/bin/env python3
"""負semicolonエラー後の現在行継承。未実装条件も失敗として保持する。"""
# TODO(agent): UNVERIFIED 負のEx現在行をCoreの安全なPosとは別に保持する。
from pathlib import Path
import importlib.util,json
p=Path(__file__).with_name('pty-global-read-report.py');s=importlib.util.spec_from_file_location('r',p);r=importlib.util.module_from_spec(s);s.loader.exec_module(r)
ROOT=r.ROOT;r.ROOT=ROOT/'target/address-context-observer';(r.ROOT/'target').mkdir(parents=True,exist_ok=True);r.OTHER=b'unused\n'
text=b'abcdef\n \tsecond\nthird\nfourth\nlast\n'
def settle(screen):return b'q' if '-- More --' in screen['rows'][-1] else b'\r' if 'Press ENTER' in screen['rows'][-1] else b''
fixtures=[('direct-print',text,b':-3;.+5\r',[b':print\r',settle])] + [(label,text,b':-3;.+5\r',[keys,b':print\r',settle]) for label,keys in [('j',b'j'),('k',b'k'),('h',b'h'),('l',b'l'),('esc',b'\x1b'),('redraw',b'\x0c'),('goto',b'1G'),('insert',b'i\x1b')]]
rows=[]
for label,original,command,following in fixtures:
 row={'label':label}
 for key,native in [('native',True),('rust',False)]:
  ready=(lambda sc:sc['rows'][0]=='' and sc['rows'][1]=='~') if not original else None
  row[key]=r.observe((label,original,b':set noro\r',command,False),b'',native,following=[settle]+following+[b'\x0c', b':1\r'],startup_ready=ready)
 row['differences']=[k for k in ['post','acknowledged','following','saved','source','exit','restored'] if row['native'][k]!=row['rust'][k]]
 for k in ['native','rust']:assert bytes(row[k]['saved'])==original and bytes(row[k]['source'])==original
 rows.append(row);ROOT.joinpath('target/address-context-pty.json').write_text(json.dumps(rows));print(label,row['differences'],flush=True)
assert len(rows)==9
assert not any(row['differences'] for row in rows)
