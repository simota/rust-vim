#!/usr/bin/env python3
"""外部コマンドへの実TTY継承と編集への復帰をNativeと比較する。"""
import fcntl,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
NATIVE=os.environ.get('RV_REFERENCE_VIM',shutil.which('vim'))
BINARY=Path(os.environ.get('RV_SHELL_PTY_BINARY',ROOT/'target/debug/rust-vim'))
SCREEN=Path(os.environ.get('RV_SHELL_PTY_SCREEN',ROOT/'target/debug/examples/command-screen'))
OUTPUT=Path(os.environ.get('RV_SHELL_PTY_OBSERVATIONS','/tmp/rust-vim-shell-pty.json'))
observations=[]
assert subprocess.check_output([NATIVE,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')

def run(case,native):
    with tempfile.TemporaryDirectory(prefix='rust-vim-shell-pty-') as directory:
        base=Path(directory);filename={'filename':b'body.txt','filename-space':b'body name.txt','filename-raw':b'body\xff.txt','filename-markers':b'body!#%.txt'}.get(case,b'body');target=base/os.fsdecode(filename);target.write_bytes(b'abcdef\n');state=base/'child.json';ready=base/'ready'
        argument={'argument-raw':b'argument\xff.txt','argument-unicode':'argumentÿ.txt'.encode(),'argument-overlong':b'argument\xc0\xaf.txt','argument-markers':b'argument!#%\xff.txt'}.get(case)
        if argument is not None:(base/os.fsdecode(argument)).write_bytes(b'argument\n')
        child=base/'child.py'
        child.write_text('import os,json,time,sys\nfrom pathlib import Path\n'+
            'Path('+repr(str(ready))+').write_text("ready")\n'+
            ('value=input()\n' if case in ('input','typeahead') else 'value=""\n')+
            ('time.sleep(30)\n' if case=='interrupt' else '')+
            'result={"tty":[os.isatty(i) for i in range(3)],"input":value}\n'+
            ('result["args"]=[list(os.fsencode(arg)) for arg in sys.argv[1:]]\n' if case.startswith(('filename','argument')) else '')+
            'Path('+repr(str(state))+').write_text(json.dumps(result))\n'+
            ('raise SystemExit('+case[4:]+')\n' if case.startswith('exit') else ''))
        master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
        def session():
            os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
        args=([NATIVE,'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(BINARY),'-u','NONE'])+[str(target)]
        proc=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,preexec_fn=session,env={**os.environ,'TERM':'xterm-256color','SHELL':'/bin/sh'},cwd=base if argument is not None else None)
        raw=bytearray()
        def wait(predicate):
            end=time.monotonic()+10
            while not predicate():
                if proc.poll() is not None:
                    assert predicate(),(case,native,proc.returncode,bytes(raw[-3000:]))
                    return
                if time.monotonic()>end:raise AssertionError((case,native,'timeout',bytes(raw[-3000:])))
                if select.select([master],[],[],.02)[0]:raw.extend(os.read(master,65536))
        def send(data):os.write(master,data)
        def shell_history():
            shell = base / 'shell'
            called = base / 'argv'
            shell.write_text('#!/bin/sh\nprintf "%s|%s|%s\\n" "$#" "$1" "$2" >> ' + str(called) + '\n')
            shell.chmod(0o755)
            send(f':set shell={shell}\r'.encode())
            expected = []
            if case == 'missing-shell-history':
                def footer():
                    screen = json.loads(subprocess.check_output(
                        [SCREEN, '--full'],
                        input=bytes(raw), timeout=10))
                    return ''.join(screen['grid'][-1]).rstrip()
                for command in (b':!!', b':!echo !'):
                    send(command)
                    wait(lambda: footer() == command.decode())
                    send(b'\r')
                    wait(lambda: footer() == 'E34: No previous command')
                assert not called.exists()
                return
            commands = [(b':!\r', ''), (b':!!\r', '')]
            if case == 'empty-after-command':
                commands.insert(0, (b':!echo before\r', 'echo before'))
            elif case == 'adjacent-shell-history':
                commands = [
                    (b':!printf A\\\r', 'printf A\\'),
                    (b':!!!\r', 'printf A!'),
                    (b':!!\r', 'printf A!'),
                    (b':!printf A\\\r', 'printf A\\'),
                    (b':!before !! after\r', 'before printf A! after'),
                    (b':!!\r', 'before printf A! after'),
                ]
            for index, (command, argument) in enumerate(commands):
                offset = len(raw)
                send(command)
                wait(lambda: b'Press ENTER or type command to continue' in raw[offset:])
                expected.append('2|-c|' + argument)
                assert called.read_text().splitlines() == expected
                if index + 1 < len(commands):
                    send(b'\r')
        try:
            wait(lambda:b'abcdef' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw))
            history = case in ('empty-shell-history', 'empty-after-command', 'missing-shell-history',
                               'adjacent-shell-history')
            if history:
                shell_history()
            elif case=='missing':
                send(b':set shell=/nonexistent/rust-vim-shell\r');time.sleep(.15);send(b':!true\r')
            else:
                command=(':!/usr/bin/python3 '+str(child)+(' %:t:S' if case.startswith('filename') else '')).encode()
                if argument is not None:command+=b' argument\t'
                send(command+b'\r'+(b'x' if case=='typeahead' else b''))
            if case in ('input','interrupt','typeahead'):
                wait(ready.exists);send(b'payload\r' if case in ('input','typeahead') else b'\x03')
            if case != 'missing-shell-history':
                wait(lambda:b'Press ENTER or type command to continue' in raw)
            if not history and case not in ('interrupt','missing'):
                actual=json.loads(state.read_text());expected={'tty':[True]*3,'input':'payload' if case in ('input','typeahead') else ''};expected.update({'args':[list(filename)]} if case.startswith('filename') else {'args':[list(argument)]} if argument is not None else {});assert actual==expected,actual
            if case=='exit7':
                assert b'7' in raw
                assert b'shell returned 7' in raw
            if case.startswith('exit') and case not in ('exit0','exit122'):
                assert ('shell returned '+case[4:]).encode() in raw
            if case=='exit0':assert b'shell returned' not in raw
            if case=='exit122':assert b'Cannot execute shell /bin/sh' in raw
            if case=='interrupt':assert b'Command terminated' in raw
            if case=='missing':assert b'Cannot execute shell /nonexistent/rust-vim-shell' in raw
            if case=='missing-shell-history':send(b'x:wq\r')
            elif case=='typeahead':send(b':wq\r')
            elif case=='ack-tail':send(b'\rx:wq\r')
            else:
                send(b'x' if case=='ack-x' else b'\r');time.sleep(.15);send(b':wq\r' if case=='ack-x' else b'x:wq\r')
            wait(lambda:proc.poll() is not None)
            result={'exit':proc.wait(),'saved':list(target.read_bytes()),'termios_restored':termios.tcgetattr(slave)==before,'raw':list(raw)}
            assert result['exit']==0 and bytes(result['saved'])==b'bcdef\n' and result['termios_restored'],result
            return result
        finally:
            if proc.poll() is None:proc.kill();proc.wait()
            os.close(master);os.close(slave)

for case in os.environ.get('RV_SHELL_PTY_CASES','success,input,typeahead,exit7,missing,interrupt,ack-x,exit122,exit0,exit1,exit126,exit127,exit255,filename,filename-space,filename-raw,filename-markers,ack-tail,argument-raw,argument-unicode,argument-overlong,argument-markers,empty-shell-history,empty-after-command,missing-shell-history,adjacent-shell-history').split(','):
    item={'case':case};observations.append(item)
    errors=[]
    for label,native in [('native',True),('rust',False)]:
        try:item[label]=run(case,native)
        except Exception as error:
            item[label]={'error':str(error)};errors.append(label)
        finally:OUTPUT.write_text(json.dumps(observations))
    assert not errors,(case,errors)
    print('shell actual pty',case,'TTY/save/terminal restoration matched',flush=True)
