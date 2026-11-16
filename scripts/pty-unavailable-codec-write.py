#!/usr/bin/env python3
"""任意codecのshell write/write!と失敗後のACK復帰を64実PTYで検証する。"""
import fcntl,itertools,json,os,pty,re,select,shutil,struct,subprocess,tempfile,termios,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];rows=[];output=Path('/tmp/rust-vim-unavailable-codec-write-pty.json')
PROMPT='Press ENTER or type command to continue'
SCREEN=str(ROOT/'target/debug/examples/command-screen')

def run(name,data,binary,temporary,force,native):
    result={'name':name,'data':list(data),'binary':binary,'temporary':temporary,'force':force,'native':native};raw=bytearray()
    with tempfile.TemporaryDirectory(prefix='rv-codec-write-pty-') as directory:
        root=Path(directory);launch=root/'launch';launch.write_bytes(b'launch\n');source=root/'source';source.write_bytes(data);got=root/'got';saved=root/'saved'
        master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
        def own():os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)
        args=([shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE'] if native else [str(ROOT/'target/debug/rust-vim'),'-u','NONE'])+[str(launch)]
        proc=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,preexec_fn=own,env={**os.environ,'TERM':'xterm-256color','SHELL':'/bin/sh'})
        def pump(duration):
            end=time.monotonic()+duration
            while time.monotonic()<end:
                if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:raw.extend(os.read(master,65536))
        def wait(predicate):
            end=time.monotonic()+10
            while not predicate():
                if proc.poll() is not None:
                    assert predicate(),(result,bytes(raw[-1500:]))
                    return
                assert time.monotonic()<end,(result,bytes(raw[-1500:]))
                pump(.02)
        def acknowledgement():
            if not raw:return False
            state=json.loads(subprocess.check_output([SCREEN,'--full'],input=bytes(raw),timeout=10))
            if ''.join(state['grid'][state['cursor'][1]]).rstrip()!=PROMPT:return False
            codes=re.findall(r'\bE(?:213|482):','\n'.join(''.join(row) for row in state['grid']))
            expected=['E213:','E482:'] if temporary and name!='utf-16le' else []
            assert codes==expected,(result,codes,expected,state)
            result.update(ack=PROMPT,diagnostics=codes)
            return True
        try:
            wait(lambda:b'launch' in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]',b'',raw))
            commands=['set shell=/bin/sh '+('stmp' if temporary else 'nostmp')+(' nofixeol' if native else ''),'edit! ++nobin ++enc=utf-8 ++bad=keep '+str(source),'setlocal '+('bin' if binary else 'nobin')]
            for command in commands:os.write(master,(':'+command+'\r').encode());pump(.2)
            command=('write!' if force else 'write')+' ++enc='+name+' ++'+('bin' if binary else 'nobin')+' !cat >'+str(got)
            raw.clear();os.write(master,(':'+command+'\r').encode());wait(acknowledgement)
            os.write(master,b'\r');pump(.2);os.write(master,(':wq! ++enc=utf-8 '+str(saved)+'\r').encode());wait(lambda:proc.poll() is not None)
            expected_child=(None if name!='utf-16le' else b'' if not data else (b'' if binary else b'\xff\xfe')+b'A\0\n\0') if temporary else b'A\n' if data else b'\n'
            actual_child=got.read_bytes() if got.exists() else None
            expected_saved=(b'\xef\xbb\xbf' if data and not binary else b'')+(b'A\n' if data else b'')
            result.update(exit=proc.wait(),child=list(actual_child) if actual_child is not None else None,expected_child=list(expected_child) if expected_child is not None else None,saved=list(saved.read_bytes()),expected_saved=list(expected_saved),restored=termios.tcgetattr(slave)==before,source=list(source.read_bytes()),launch=list(launch.read_bytes()))
            assert result['exit']==0 and result['restored'] and actual_child==expected_child and saved.read_bytes()==expected_saved and source.read_bytes()==data and launch.read_bytes()==b'launch\n',result
            return result
        except Exception as error:result['error']=str(error);raise
        finally:
            result['raw']=list(raw);Path('/tmp/rust-vim-unavailable-codec-write-pty-last.json').write_text(json.dumps(result,indent=2))
            if proc.poll() is None:proc.kill();proc.wait()
            os.close(master);os.close(slave)
for name,data,binary,temporary,force in itertools.product(['not-a-codec','cp-932','ucs-bom','utf-16le'],[b'',b'\xef\xbb\xbfA\n'],[False,True],[False,True],[False,True]):
    row={'name':name,'data':list(data),'binary':binary,'temporary':temporary,'force':force};rows.append(row)
    try:
        row['native']=run(name,data,binary,temporary,force,True);row['rust']=run(name,data,binary,temporary,force,False)
        assert all(row['native'][key]==row['rust'][key] for key in ['child','expected_child','saved','expected_saved','restored','source','launch','ack','diagnostics'])
    finally:output.write_text(json.dumps(rows,indent=2))
    print(name,bool(data),binary,temporary,force,'shell write/ACK/termios matched',flush=True)
assert len(rows)==64
