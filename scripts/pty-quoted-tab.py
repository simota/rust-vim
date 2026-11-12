from pathlib import Path
import importlib.util,json
spec=importlib.util.spec_from_file_location('report',Path(__file__).resolve().with_name('pty-global-read-report.py'));report=importlib.util.module_from_spec(spec);spec.loader.exec_module(report);report.OTHER=b'unused\n'
import os
output=Path(os.environ.get('RV_QUOTED_TAB_PTY_OBSERVATIONS',Path(__file__).resolve().parents[1]/'target/quoted-tab-pty.json'));output.parent.mkdir(parents=True,exist_ok=True);rows=[]
for mapped in [False,True]:
 for name,command,tail in [('tail',b':bogus\x16',[b'\t',b'\x1b\x0c']),('ctrl-c',b':bogus\x16',[b'\x03',b'\x1b\x0c']),('middle',b':bogus\x1b[D\x16',[b'\t',b'\x1b\x0c']),('boundary',b':'+b'x'*78+b'\x16',[b'\t',b'\x1b\x0c'])]:
  row={'name':name,'mapped':mapped,'command':list(command)}
  for side,native in [('native',True),('rust',False)]:
   row[side]=report.observe((name,b'alpha\nnext\nlast\n',b':cmap <Tab> X\r' if mapped else b'',command,False),b'',native,following=tail,settle_command_escape=False)
  row['differences']=[k for k in ['post','acknowledged','following','saved','source','exit','restored'] if row['native'][k]!=row['rust'][k]];rows.append(row);output.write_text(json.dumps(rows));print(name,mapped,row['differences'],flush=True)
  for side in ['native','rust']:assert row[side]['source']==row[side]['saved']==list(b'alpha\nnext\nlast\n') and row[side]['exit']==0 and row[side]['restored']
assert len(rows)==8 and not any(r['differences'] for r in rows)
