#!/usr/bin/env python3
"""Normal Ctrl-D/Ctrl-Uの画面行数、countと折返しをNativeと比較する。"""
from pathlib import Path
import importlib.util,json,os,shlex,subprocess,tempfile
ROOT=Path(__file__).resolve().parents[1]
spec=importlib.util.spec_from_file_location('observer',ROOT/'scripts/pty-command-line-wrap-resize.py')
r=importlib.util.module_from_spec(spec);spec.loader.exec_module(r)
long=b'abcdef\n'+b''.join(('  line%02d words\n'%i).encode() for i in range(1,65))
fixtures=[
 ('short',b'abcdef\nnext\nlast\n', (24,80),b'\x04',[b'\x04']),
 ('long-counts',long,(24,80),b'\x04',[b'\x04',b'3\x04',b'\x04',b'999\x04',b'\x04']),
 ('small-counts',long,(7,20),b'\x04',[b'2\x04',b'\x04',b'999\x04']),
 ('wrapped',b'abcdef\n'+b''.join((('x'*(10+i%4*17))+str(i)+'\n').encode() for i in range(1,32)),(7,20),b'\x04',[b'\x04',b'2\x04',b'\x04']),
 ('number',long,(7,20),b':set nu\r\x04',[b'3\x04',b'\x04']),
 ('tabs',b'abcdef\n'+b''.join(('\twords'+str(i)+'\tend\n').encode() for i in range(1,32)),(7,20),b'\x04',[b'\x04',b'2\x04']),
 ('wide',b'abcdef\n'+b''.join((('界é'*10)+str(i)+'\n').encode() for i in range(1,32)),(7,20),b'\x04',[b'2\x04',b'\x04']),
 ('control',b'abcdef\n'+b''.join((('\u0080\x01'*8)+str(i)+'\n').encode() for i in range(1,32)),(7,20),b'\x04',[b'\x04',b'2\x04']),
]
fixtures += [
 ('up-short',b'abcdef\nnext\nlast\n',(24,80),b'G',[b'\x15',b'2\x15',b'\x04']),
 ('up-long',long,(24,80),b'G',[b'\x15',b'3\x15',b'\x04',b'\x15',b'999\x15',b'\x15']),
 ('up-reuse-down-count',long,(7,20),b'30G',[b'2\x04',b'\x15',b'1\x15',b'\x04',b'\x15']),
 ('up-wrapped',fixtures[3][1],(7,20),b'G',[b'\x15',b'\x15',b'1\x15',b'\x04',b'2\x15']),
 ('up-number',long,(7,20),b':set nu\rG',[b'3\x15',b'\x15',b'\x04']),
 ('up-tabs',fixtures[5][1],(7,20),b'G',[b'\x15',b'2\x15',b'\x04']),
 ('up-wide',fixtures[6][1],(7,20),b'G',[b'2\x15',b'\x15',b'\x04']),
 ('up-control',fixtures[7][1],(7,20),b'G',[b'\x15',b'2\x15',b'\x04']),
 ('up-resize-reset',long,(12,80),b'G',[b'2\x15',(8,80),b'\x15',b'\x04']),
 ('up-status-line',long,(8,80),b':set ls=2\rG',[b'\x15',b'2\x15',b'\x04']),
 ('scroll-count',long,(24,80),b':set scr=3\rG',[
     b'\x15',b'2\x04',b':set scr?\r',b':setglobal scr?\r',b'\x15']),
 ('scroll-zero-and-resize',long,(24,80),b':set scr=4\r',[
     (24,100),b':set scr?\r',(12,100),b':set scr?\r',b':set scr=0\r',b':setglobal scr?\r']),
 ('scroll-scope-and-error',long,(24,80),b':set scr=4\r',[
     b':setglobal scr=-1\r',b':setlocal scr<\r',b':set scr?\r',b':setglobal scr?\r',
     b':set scr=24\r',b':setglobal scr?\r']),
 ('scroll-current-value',long,(24,80),b':setlocal scr=3\r',[
     b':setlocal scr=\t',b'\r',b':setglobal scr=\t',b'\x1b\x0c']),
]
if __name__=='__main__':
 assert subprocess.check_output([r.VIM,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
 observations=[]
 with tempfile.TemporaryDirectory(prefix='rv-half-page-') as directory:
  wrapper=Path(directory)/'rust-vim';wrapper.write_text('#!/bin/sh\nexec '+shlex.quote(r.BINARY)+' -u NONE "$@"\n');wrapper.chmod(0o700);r.BINARY=str(wrapper)
  for label,text,dimensions,command,steps in fixtures:
   r.TEXT=text;row={'label':label,'text':list(text),'dimensions':dimensions,'command':list(command),'steps':[list(s) for s in steps]}
   for key,native in [('native',True),('rust',False)]:row[key]=r.observe(label,native,dimensions,command,steps)
   row['differences']=[k for k in ['snapshots','saved','source','exit','restored'] if row['native'][k]!=row['rust'][k]]
   observations.append(row);ROOT.joinpath('target/half-page-pty.json').write_text(json.dumps({'observations':observations}));print(label,row['differences'],flush=True)
 assert len(observations)==len(fixtures)
 assert not any(row['differences'] for row in observations)
