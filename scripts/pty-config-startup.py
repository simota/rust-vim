#!/usr/bin/env python3
"""起動設定の実行・診断・保存と端末属性復元を実ptyで検証する。"""
import fcntl,json,os,pty,select,struct,subprocess,tempfile,termios,time
from pathlib import Path

cases = [
    ('default', b'nmap Q xx\n', [], b'Q', b'cdef\n', []),
    ('explicit', b'nmap Q x\n', ['-u', 'CONFIG'], b'Q', b'bcdef\n', []),
    ('disabled', b'nmap Q xx\n', ['-u', 'NONE'], b'x', b'bcdef\n', []),
    ('error-continues', b'set badoption\nnmap Q x\n', [], b'Q', b'bcdef\n', [':1:']),
    ('skipped-blocks', b'if 0\nnmap Q 3x\nendif\nfunction F()\nnmap Q 4x\nendfunction\nnmap Q x\n', [], b'Q', b'bcdef\n', [':1:', ':4:']),
    ('invalid-utf8', b'set \xff\nnmap Q x\n', [], b'Q', b'bcdef\n', [':1:', 'UTF-8']),
    ('many-errors', b'set badoption\n'*35+b'nmap Q x\n', [], b'Q', b'bcdef\n', [':1:', ':35:']),
    ('async-order', b'edit! AUX\nnormal! x\nwrite\nnmap Q x\n', [], b'Q', b'abcdef\n', ['"~/aux" 1L, 7B"~/aux" "~/aux" 1L, 6B written']),
    ('text-created', b'normal! iZ\n', [], b'', b'Z\n', []),
    ('missing-config', None, [], b'x', b'bcdef\n', []),
    ('read-error', None, [], b'x', b'bcdef\n', ['init.vim:']),
]
binary=os.environ.get('RV_BIN','target/debug/rust-vim')
output=Path(os.environ.get('RV_CONFIG_PTY_OBSERVATIONS','/tmp/rust-vim-config-startup-pty.json'))
observations=[]
for name,config,args,keys,expected,reports in cases:
    with tempfile.TemporaryDirectory(prefix='rust-vim-config-pty-') as directory:
        root=Path(directory);path=root/'.config/rust-vim/init.vim';path.parent.mkdir(parents=True)
        source=root/'input';source.write_bytes(b'abcdef\n');aux=root/'aux';aux.write_bytes(b'abcdef\n')
        if config is None:
            if name!='missing-config':path.mkdir()
        else:path.write_bytes(config.replace(b'AUX',os.fsencode(aux)))
        master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0));before=termios.tcgetattr(slave)
        process=subprocess.Popen([binary,*[str(path) if arg=='CONFIG' else arg for arg in args],str(source)],stdin=slave,stdout=slave,stderr=slave,env={**os.environ,'HOME':str(root),'TERM':'xterm-256color'})
        data=bytearray();screens=[]
        def pump(seconds):
            end=time.monotonic()+seconds
            while time.monotonic()<end:
                if select.select([master],[],[],min(.02,max(0,end-time.monotonic())))[0]:data.extend(os.read(master,65536))
        def send(value):
            for byte in value:os.write(master,bytes([byte]));pump(.01)
        def screen(record=True):
            pump(.08)
            value=json.loads(subprocess.check_output(['target/debug/examples/command-screen','--full'],input=data))
            if record:screens.append(value)
            return "\n".join("".join(row) for row in value["grid"])
        try:
            if name == 'async-order':
                deadline=time.monotonic()+10
                while 'Press ENTER or type command to continue' not in screen(record=False):
                    assert process.poll() is None and time.monotonic()<deadline,(name,'startup save')
                initial=screen()
                assert initial.splitlines()[0].strip()==reports[0],(name,initial)
                assert aux.read_bytes()==b'bcdef\n' and source.read_bytes()==b'abcdef\n'
            else:
                pump(.4);initial=screen()
            # G reaches the last output page; ENTER closes the final acknowledgement.
            if reports:
                assert any(marker in initial for marker in reports[:1]),(name,initial)
                send(b'G');last=screen()
                assert all(marker in initial+last for marker in reports),(name,initial,last)
                send(b'\r')
            send(keys+b':wq\r');deadline=time.monotonic()+10
            while process.poll() is None:assert time.monotonic()<deadline,(name,screen());pump(.02)
            assert process.wait()==0 and termios.tcgetattr(slave)==before,(name,'process/terminal')
            item={'name':name,'config':None if config is None else list(config),'args':args,'keys':list(keys),'expected':list(expected),'actual':list(source.read_bytes()),'auxiliary':list(aux.read_bytes()),'screens':screens,'raw':list(data),'terminal_restored':True}
            observations.append(item);output.write_text(json.dumps(observations,ensure_ascii=False))
            assert source.read_bytes()==expected,item
            assert aux.read_bytes()==(b'cdef\n' if name=='async-order' else b'abcdef\n'),item
            print('startup pty:',name,'passed',flush=True)
        finally:
            if process.poll() is None:process.kill();process.wait()
            os.close(master);os.close(slave)
print('startup pty: 11 saves and terminal restorations passed')
