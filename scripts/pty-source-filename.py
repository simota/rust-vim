#!/usr/bin/env python3
"""Compare filename variables and their diagnostics in a real terminal."""
import fcntl
import importlib.util
import json
import os
from pathlib import Path
import pty
import select
import signal
import struct
import subprocess
import tempfile
import termios
import time

spec = importlib.util.spec_from_file_location('observer', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_SOURCE_FILENAME_PTY', 'target/source-filename-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)

def startup(native, command_line, variable_source, script, inputs, link, arguments=(), steps=()):
    with tempfile.TemporaryDirectory(prefix='rv-source-file-') as directory:
        root = Path(directory)
        path = root / os.fsdecode(variable_source)
        path.parent.mkdir(exist_ok=True)
        path.write_bytes(script)
        for name, content in inputs.items():
            (root / name).write_bytes(content)
        capture = root / 'capture-args'
        if capture.is_file():
            capture.chmod(0o755)
        if link:
            (root / link[0]).symlink_to(root / link[1])
        args = [report.VIM, '-N', '-n', '-i', 'NONE', '--noplugin', '-u'] if native else [report.BINARY, '-u']
        args.append(os.fsdecode(command_line))
        args.extend(os.fsdecode(argument) for argument in arguments)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        initial = termios.tcgetattr(slave)
        def own_terminal():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)
        process = subprocess.Popen(args, cwd=root, stdin=slave, stdout=slave, stderr=slave,
                                   env={**os.environ, 'TERM': 'xterm-256color'}, preexec_fn=own_terminal)
        data = bytearray()
        confirmations = 0
        try:
            stop = time.monotonic() + 10
            while process.poll() is None:
                if select.select([master], [], [], .05)[0]:
                    try:
                        data.extend(os.read(master, 65536))
                    except OSError:
                        if process.poll() is None:
                            raise
                shown = data.count(b'Press ENTER or type command to continue')
                if shown > confirmations and process.poll() is None:
                    os.write(master, b'\r')
                    confirmations = shown
                if steps and steps[0][0] in report.plain(data) and process.poll() is None:
                    os.write(master, steps[0][1])
                    steps = steps[1:]
                assert time.monotonic() < stop, (args,bytes(data[-1500:]))
            while select.select([master], [], [], 0)[0]:
                try:
                    data.extend(os.read(master, 65536))
                except OSError:
                    break
            witness = root/'captured'
            assert not steps, (args, steps, bytes(data[-1500:]))
            return {'exit':process.wait(),'restored':termios.tcgetattr(slave)==initial,
                    'captured':list(witness.read_bytes().replace(os.fsencode(root),b'<cwd>')) if witness.exists() else None,
                    'raw':list(data)}
        finally:
            if process.poll() is None:
                process.send_signal(signal.SIGKILL)
                process.wait()
            os.close(master)
            os.close(slave)

default = b'folder space/init.vim'
cases = [
    ('read-source-path',default,default,b'0r <sfile>:h/payload.txt\nw! captured\nq!\n',
      {'folder space/payload.txt':b'PAYLOAD\n'},None,b'PAYLOAD\n\n'),
    ('same-line-after-read',default,default,b'" first\n0r <sfile>:h/payload.txt | 0r <slnum>.txt\nw! captured\nq!\n',
      {'folder space/payload.txt':b'PAYLOAD\n','2.txt':b'LINE TWO\n'},None,b'LINE TWO\nPAYLOAD\n\n'),
    ('source-file-line',default,default,b'" first\n0r <sflnum>.txt\nw! captured\nq!\n',
      {'2.txt':b'FIRST PHYSICAL LINE\n'},None,b'FIRST PHYSICAL LINE\n\n'),
    ('source-meta',default,default,b'" first\n!echo "<sfile>" "<slnum>" "<sflnum>" "<SID>" "<stack>" > captured\nq!\n',
      {},None,b'<cwd>/folder space/init.vim 2 2 <SNR>1_ <cwd>/folder space/init.vim[2]\n'),
    ('directory-link',b'linked/init.vim',b'real/init.vim',b'!echo "<sfile>" > captured\nq!\n',
      {},('linked','real'),b'<cwd>/real/init.vim\n'),
    ('file-link',b'linked.vim',b'real/init.vim',b'!echo "<sfile>" > captured\nq!\n',
      {},('linked.vim','real/init.vim'),b'<cwd>/linked.vim\n'),
    ('raw-name',b'raw\xff.vim',b'raw\xff.vim',b'!echo "<sfile>" > captured\nq!\n',{},None,b'<cwd>/raw\xff.vim\n'),
    ('continued-shell-line',default,default,
      b'" first\n!echo "<slnum>"\n  "\\ middle comment\n  \\ "<sfile>:t" > captured\nq!\n',
      {},None,b'2 init.vim\n'),
    ('continued-file-line',default,default,
      b'" first\n0r\n \\ <sflnum>.txt\nw! captured\nq!\n',
      {'2.txt':b'FIRST PHYSICAL LINE\n'},None,b'FIRST PHYSICAL LINE\n\n'),
    ('cpoptions-controlled-lines',default,default,
      b'set cpo+=C\n!echo first > captured\n \\ wrong >> captured\nset cpo-=C\n'
      b'!echo "<slnum>"\n \\ last >> captured\nq!\n',{},None,b'first\n5 last\n'),
]
rows = []
for label, config, path, script, inputs, link, expected in cases:
    row = {'name':label}
    for side,native in [('native',True),('rust',False)]:
        row[side] = startup(native,config,path,script,inputs,link)
    for side in ('native','rust'):
        assert row[side]['exit'] == 0 and row[side]['restored'], (label, side, row[side])
    row['differences'] = [field for field in ('exit','restored','captured') if row['native'][field]!=row['rust'][field]]
    assert bytes(row['native']['captured']) == expected, (label, row['native']['captured'], row['rust']['captured'])
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(label,row['differences'],flush=True)

capture_script = b'#!/bin/sh\nprintf "%s\\000" "$@" > captured\n'
for label, arguments, script, steps, inputs, expected in [
    ('single-startup-argument', (b'a b.txt',), b'!./capture-args ##\nq!\n',
     (), {'capture-args': capture_script}, b'a b.txt\0'),
    ('raw-startup-arguments', (b'a b.txt', b'raw\xff.txt', b'tick`and\\slash.txt'),
     b'!./capture-args ##\nq!\n', (), {'capture-args': capture_script},
     b'a b.txt\0raw\xff.txt\0tick`and\\slash.txt\0'),
    ('read-combined-startup-name', (b'a b.txt', b'raw\xff[1].txt'),
     b'0r ##<.payload\nw! captured\nq!\n', (),
     {os.fsdecode(b'a b.txt raw\xff[1].payload'): b'COMBINED\n'}, b'COMBINED\nBODY\n'),
    ('complete-startup-glob', (b'a[1].txt',), b'',
     ((b'BODY', b':e ##\t'), (b'a1.txt', b'\r:w! captured\r:q!\r')),
     {'a1.txt': b'GLOB\n'}, b'GLOB\n'),
]:
    inputs = {os.fsdecode(argument): b'BODY\n' for argument in arguments} | inputs
    row = {'name': label}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = startup(native, default, default, script, inputs, None, arguments, steps)
        assert row[side]['exit'] == 0 and row[side]['restored'], (label, side, row[side])
    row['differences'] = [
        side for side in ('native', 'rust') if row[side]['captured'] != list(expected)
    ]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(label, row['differences'], flush=True)

for token in ('<sfile>','<slnum>','<sflnum>','<SID>','<stack>','<afile>','<abuf>','<amatch>','#<1','#<-1'):
    case = (token,b'BODY\n',b'',f':read {token} | set number\r'.encode(),False)
    row = {'name':token}
    for side,native in [('native',True),('rust',False)]:
        row[side] = report.observe(case,b'',native)
        assert row[side]['exit']==0 and row[side]['restored']
        assert bytes(row[side]['source']) == bytes(row[side]['saved']) == b'BODY\n'
    row['differences'] = [field for field in ('post','acknowledged','source','saved','exit','restored')
                          if row['native'][field]!=row['rust'][field]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(token,row['differences'],flush=True)

assert len(rows)==24 and not any(row['differences'] for row in rows)
