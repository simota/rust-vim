#!/usr/bin/env python3
"""入力一時file書込み中のOS SIGINT・子の未起動・全画面/保存を照合する。"""
#!/usr/bin/env python3
"""global readの可変reportとACK後の全画面をNative/Mainで厳密に比較する。"""
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import resource
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time
import signal

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT/'target/preparation-sigint-pty.json'
VIM = shutil.which('vim')
VERSION = subprocess.check_output([VIM, '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
BINARY = str(Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve())
SCREEN = str(ROOT / 'target/debug/examples/command-screen')
WARNING = 'W10: Warning: Changing a readonly file'
TEXT = b'abcdef\nnext\nlast\n'


def plain(raw):
    return re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw)


_shim_directory = tempfile.TemporaryDirectory(prefix='rv-filter-signal-shim-')
LIBRARY = str(Path(_shim_directory.name)/'signal.so')
subprocess.run(['cc','-shared','-fPIC','-Wall','-Wextra','-Werror',str(ROOT/'crates/rust-vim/tests/support/filter_input_signal.c'),'-ldl','-o',LIBRARY],check=True)
ROOT = ROOT/'target/preparation-sigint-observer'
(ROOT/'target').mkdir(parents=True,exist_ok=True)
OTHER=b'unused\n'
def observe(case, signal_byte, native, following=(), ready=None, startup_ready=None, terminal_codes=()):
    label, original, prelude, command = case[:4]
    warning_expected = len(case) == 4 or case[4]
    answers = after = b''
    with tempfile.TemporaryDirectory(prefix='rv-w10-sub-pty-') as directory:
        source, saved = Path(directory) / 'source', Path(directory) / 'saved'
        source.write_bytes(original)
        other = Path(directory) / 'other'
        other.write_bytes(OTHER)
        command = command.replace(b'<other>', os.fsencode(other)).replace(b'<child>',os.fsencode(Path(directory)/'child')).replace(b'<done>',os.fsencode(Path(directory)/'done'))
        source.chmod(0o644)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        raw = bytearray()

        def own_terminal():
            resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        args = [VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else [BINARY]
        if terminal_codes:
            if native:
                quoted = lambda data: '"' + ''.join('\\x%02x' % byte for byte in data) + '"'
                for name, value in terminal_codes:
                    args += ['-c', 'call setbufvar(bufnr("%"),' + quoted(b'&t_' + bytes(name)) + ',' + quoted(value) + ')']
            else:
                protocol = Path(directory) / 'terminal-codes.json'
                protocol.write_text(json.dumps(terminal_codes))
                args = [str(ROOT / 'target/debug/examples/terminal-app-driver'), str(protocol)]
        if native: args += ['--cmd', "let g:tmp=tempname() | let $RV_TEST_NATIVE_FILTER_DIR=fnamemodify(g:tmp, ':h')"]
        process = subprocess.Popen(args + [str(source)], stdin=slave, stdout=slave,
                                   stderr=slave, preexec_fn=own_terminal,
                                   env={**os.environ, 'TERM': 'xterm-256color', 'LD_PRELOAD':LIBRARY, 'RV_TEST_FILTER_INPUT_FAULT':'signal', 'RV_TEST_FILTER_INPUT_TRACE':str(Path(directory)/'trace'), 'RV_C':str(Path(directory)/'child'), 'RV_D':str(Path(directory)/'done'), 'RV_TEST_FILTER_SIGNAL_BLOCK':str(Path(directory)/'blocked'), 'RV_TEST_FILTER_SIGNAL_RELEASE':str(Path(directory)/'release')})

        def pump(duration):
            end = time.monotonic() + duration
            while time.monotonic() < end:
                if select.select([master], [], [], min(.01, max(0, end - time.monotonic())))[0]:
                    raw.extend(os.read(master, 65536))

        def wait(predicate):
            end = time.monotonic() + 10
            while not predicate():
                if process.poll() is not None:
                    assert predicate(), bytes(raw[-1500:])
                    return
                assert time.monotonic() < end, bytes(raw[-1500:])
                pump(.02)

        def screen():
            full = json.loads(subprocess.check_output([SCREEN, '--full'], input=bytes(raw), timeout=10))
            return {'cursor': full['cursor'],
                    'rows': [''.join(row).rstrip().replace(directory, '<root>') for row in full['grid']]}

        try:
            wait(lambda: (original.split(b'\n')[0] in plain(raw) if startup_ready is None else startup_ready(screen()))
                 and not termios.tcgetattr(slave)[3] & termios.ISIG)
            os.write(master, prelude)
            pump(.2)
            original = source.read_bytes()
            offset = len(raw)
            start = time.monotonic()
            os.write(master, command)
            wait(lambda: (Path(directory)/'blocked').exists())
            process.send_signal(signal.SIGINT)
            pump(.05)
            (Path(directory)/'release').touch()
            if answers:
                pump(.12)
                os.write(master, answers)
            if warning_expected:
                wait(lambda: WARNING.encode() in plain(raw[offset:]) and termios.tcgetattr(slave)[3] & termios.ISIG)
                pump(.12)
                during = screen()
                attributes = termios.tcgetattr(slave)
                assert not attributes[3] & (termios.ICANON | termios.ECHO)
                assert attributes[3] & termios.ISIG
                assert source.read_bytes() == original
                if signal_byte:
                    os.write(master, signal_byte)
                wait(lambda: not termios.tcgetattr(slave)[3] & termios.ISIG)
                resumed = time.monotonic() - start
                assert (resumed < .8 if signal_byte else .8 < resumed < 2.5), resumed
                pump(.2)
            else:
                pump(.2)
                assert WARNING.encode() not in plain(raw[offset:])
                assert not termios.tcgetattr(slave)[3] & termios.ISIG
                during = None
                resumed = time.monotonic() - start
            if after and signal_byte != b'\x03':
                os.write(master, after)
                pump(.2)
            if b'\x1b' in command and signal_byte != b'\x03':
                pump(1.1)
            if len(case) > 5 and case[5]:
                os.write(master, case[5])
                pump(1.1 if b'\x1b' in case[5] else .2)
            if ready is not None:
                wait(lambda: ready(screen()))
                pump(.1)
            wait(lambda: (Path(directory)/'done').exists() or 'Press ENTER' in screen()['rows'][-1])
            pump(.1)
            post = screen()
            # hit-enterだけに応答し、通常状態へ余計な移動キーを入れない。
            if 'Press ENTER' in post['rows'][-1]:
                os.write(master, b'\r')
                pump(.2)
            acknowledged = screen()
            subsequent = []
            for keys in following:
                if isinstance(keys, int):
                    process.send_signal(keys)
                    pump(.25)
                    assert process.poll() is None, (keys, process.returncode, bytes(raw[-1500:]))
                    subsequent.append({'signal': int(keys), 'keys': [], 'screen': screen()})
                    continue
                if callable(keys):
                    keys = keys(screen())
                os.write(master, keys)
                pump(.25)
                subsequent.append({'keys': list(keys), 'screen': screen()})
            os.write(master, (':wq! ++enc=utf-8 ' + str(saved) + '\r').encode())
            wait(lambda: process.poll() is not None)
            row = {'native': native, 'label': label, 'signal': list(signal_byte),
                   'during': during, 'post': post, 'acknowledged': acknowledged,
                   'following': subsequent,
                   'seconds': resumed, 'saved': list(saved.read_bytes()),
                   'source': list(source.read_bytes()), 'exit': process.wait(),
                   'restored': termios.tcgetattr(slave) == before, 'raw': list(raw), 'child_started': (Path(directory)/'child').exists(), 'child_done':(Path(directory)/'done').exists(), 'input_paths':sorted(set(line.split('\t')[-1] for line in (Path(directory)/'trace').read_text().splitlines()))}
            assert row['exit'] == 0 and row['restored'] and source.read_bytes() == original
            return row
        except BaseException:
            (ROOT / 'target/global-read-report-pty-unexpected.json').write_text(json.dumps({
                'label': label, 'signal': list(signal_byte), 'native': native,
                'exit': process.poll(), 'raw': list(raw),
            }))
            raise
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)

def normalized(screen,paths):
    result={'cursor':screen['cursor'],'rows':screen['rows'][:]}
    for path in paths:
        result['rows']=[row.replace(path,'<input>') for row in result['rows']]
    return result
rows=[]
def compare(case,expected,child,ready=None):
    n=observe(case,b'',True,following=[b'\x0c'],startup_ready=ready)
    a=observe(case,b'',False,following=[b'\x0c'],startup_ready=ready)
    for result in [n,a]:
        assert result['child_started']==result['child_done']==child
        assert bytes(result['saved'])==expected and bytes(result['source'])==expected
        assert result['exit']==0 and result['restored']
        if not child:
            assert result['post']['rows'][-1]=='Interrupt: Press ENTER or type command to continue'
    differences=[key for key in ['saved','source','exit','restored','child_started','child_done'] if n[key]!=a[key]]
    for phase in ['post','acknowledged']:
        if normalized(n[phase],n['input_paths'])!=normalized(a[phase],a['input_paths']):differences.append(phase)
    assert len(n['following'])==len(a['following'])==1
    for i,(x,y) in enumerate(zip(n['following'],a['following'])):
        if normalized(x['screen'],n['input_paths'])!=normalized(y['screen'],a['input_paths']):differences.append(f'following.{i}')
    rows.append({'label':case[0],'native':n,'rust':a,'differences':differences})
    OUTPUT.write_text(json.dumps({'vim_version':VERSION,'observations':rows}))
    print(case[0],differences,flush=True)
text=b'abcdef\n'*20000
for readonly in [False,True]:
    for command in ['%!','write !']:
        case=(f'{command}-ro{readonly}',text,b':set '+(b'ro' if readonly else b'noro')+b'\r',(':'+command+'touch <child>;cat;touch <done>\r').encode(),False)
        compare(case,text,False)
for label,text,child in [
    ('short',b'abc\n',True),
    ('eol8192-line',b'a'*8191+b'\n',False),
    ('eol8192-multi',b'a\n'*4096,False),
    ('long-line8193',b'a'*8192+b'\n',True),
]:
    case=(label,text,b':set noro\r',b':%!touch "$RV_C";cat;touch "$RV_D"\r',False)
    compare(case,text,child,lambda screen:screen['rows'][0].startswith(text[:min(3,len(text.split(b'\n')[0]))].decode()))
assert len(rows)==8 and not any(row['differences'] for row in rows)
print('Preparation SIGINT: 8 Main/Native PTY pairs matched',flush=True)
_shim_directory.cleanup()
