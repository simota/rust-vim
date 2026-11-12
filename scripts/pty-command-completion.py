from pathlib import Path
import importlib.util,json,os,shutil,hashlib,subprocess,tempfile
reference=Path(os.environ.get('RV_COMPLETION_VIM') or shutil.which('vim')).resolve();version=subprocess.check_output([str(reference),'--version'],text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Big version without GUI' in version,'Use the Big/X11 baseline from Dockerfile (RV_COMPLETION_VIM)'
os.environ['PATH']=str(reference.parent)+os.pathsep+os.environ['PATH']
spec=importlib.util.spec_from_file_location('report',Path(__file__).resolve().with_name('pty-global-read-report.py'));report=importlib.util.module_from_spec(spec);spec.loader.exec_module(report);report.OTHER=b'unused\n'
output=Path(os.environ.get('RV_COMMAND_COMPLETION_PTY_OBSERVATIONS',Path(__file__).resolve().parents[1]/'target/command-completion-pty.json'));output.parent.mkdir(parents=True,exist_ok=True);output.with_suffix('.reference.json').write_text(json.dumps({'path':str(reference),'sha':hashlib.sha256(reference.read_bytes()).hexdigest(),'version':version}));rows=[]
cases=[('empty',b':'),('prefix',b':wr'),('multiple',b':se'),('range',b':3,1wr'),('bar',b':set nu | wr'),('substitute-bar',b':s/a|b/c/ | wr'),('substitute-pattern',b':s/a|wr'),('comment',b':"wr'),('unknown-before-bar',b':zzz | wr'),('argument',b':set nu '),('shell',b':!unlikely-no-such-prefix-'),('middle',b':wrXYZ\x1b[D\x1b[D\x1b[D')]
for name,command in cases:
 row={'kind':'command','name':name,'command':list(command)}
 for side,native in [('native',True),('rust',False)]:
  row[side]=report.observe((name,b'alpha\nnext\nlast\n',b'',command,False),b'',native,following=[b'\t',b'\t',b'\t',b'\x1b\x0c'],settle_command_escape=False)
 row['differences']=[k for k in ['post','acknowledged','following','source','saved','exit','restored'] if row['native'][k]!=row['rust'][k]];rows.append(row);output.write_text(json.dumps(rows));print(name,row['differences'],flush=True)
 for side in ['native','rust']:assert row[side]['source']==row[side]['saved']==list(b'alpha\nnext\nlast\n') and row[side]['exit']==0 and row[side]['restored']


with tempfile.TemporaryDirectory(prefix="rv-command-completion-") as directory:
    destination=Path(os.environ.get("RV_COMMAND_COMPLETION_PTY_DESTINATION",str(Path(directory)/"written")))
    def question(s):return any('Backwards range given' in line for line in s['rows'])
    def waiting(s):return any('Press ENTER' in line for line in s['rows'])
    def ack(s):return b'\r' if waiting(s) else b''
    for tail in ['!true','!false','\tbogus']:
     for answer in [b'y',b'n',b'Yy']:
      command=f'3,1write {destination} | {tail}';row={'kind':'shell','command':command,'answer':list(answer)}
      for side,native in [('native',True),('rust',False)]:
       destination.unlink(missing_ok=True);row[side]=report.observe((tail,b'alpha\n beta\nlast\n',b'',(':'+command+'\r').encode(),False),b'',native,following=[answer,ack,b'\x0c'],ready=question,following_ready={a:waiting for a in [b'y',b'Yy']});row[side]['destination']=list(destination.read_bytes()) if destination.exists() else None
      row['differences']=[k for k in ['post','acknowledged','following','source','saved','exit','restored','destination'] if row['native'][k]!=row['rust'][k]];rows.append(row);output.write_text(json.dumps(rows));print(len(rows),repr(tail),answer,row['differences'],flush=True)
      for side in ['native','rust']:assert row[side]['source']==row[side]['saved']==list(b'alpha\n beta\nlast\n') and row[side]['exit']==0 and row[side]['restored'] and row[side]['destination']==(None if answer==b'n' else list(b'alpha\n beta\nlast\n'))
    assert len(rows)==21 and not any(r['differences'] for r in rows)

cycle_cases=[
 ('reverse-first',b'',b':se',[b'\x1b[Z',b'\x1b[Z',b'\t']),
 ('reverse-active',b'',b':se',[b'\t',b'\x1b[Z',b'\x1b[Z',b'\t']),
 ('control-next-previous',b'',b':se',[b'\t',b'\x0e',b'\x10',b'\x10']),
 ('unique-history',b':old\x1b',b':wr',[b'\t',b'\x10']),
 ('comment-shift',b'',b':"wr',[b'\x1b[Z',b'\t']),
]
for ic,scs in [(False,False),(True,False),(True,True)]:
 for prefix in ['WR','set NU']:
  prelude=f':set {"ic" if ic else "noic"} {"scs" if scs else "noscs"}\r'.encode()
  cycle_cases.append((f'case-{ic}-{scs}-{prefix}',prelude,(':'+prefix).encode(),[b'\t']*3))
for name,prelude,command,steps in cycle_cases:
 row={'kind':'cycle','name':name,'prelude':list(prelude),'command':list(command)}
 for side,native in [('native',True),('rust',False)]:
  row[side]=report.observe((name,b'alpha\nnext\nlast\n',prelude,command,False),b'',native,following=steps+[b'\x1b\x0c'],settle_command_escape=False)
 row['differences']=[k for k in ['post','acknowledged','following','source','saved','exit','restored'] if row['native'][k]!=row['rust'][k]];rows.append(row);output.write_text(json.dumps(rows));print(name,row['differences'],flush=True)
 for side in ['native','rust']:assert row[side]['source']==row[side]['saved']==list(b'alpha\nnext\nlast\n') and row[side]['exit']==0 and row[side]['restored']
assert len(rows)==32 and not any(r['differences'] for r in rows)
