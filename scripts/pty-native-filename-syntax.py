#!/usr/bin/env python3
"""元byte filename置換の入力/実I/O/child argv/TTYを実Vim/Mainの20対で比較する。"""
from pathlib import Path
import errno, fcntl, hashlib, json, os, pty, resource, select, struct, subprocess, shutil, tempfile, termios, time
root = Path(__file__).resolve().parents[1]
vim = Path(os.environ.get('RV_REFERENCE_VIM', shutil.which('vim'))).resolve()
binary = Path(os.environ.get('RV_BIN', root / 'target/debug/rust-vim')).resolve()
decoder = root / 'target/debug/examples/command-screen'
output = Path(os.environ.get('RV_NATIVE_FILENAME_SYNTAX_PTY_OBSERVATIONS', root / 'target/native-filename-syntax-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
assert subprocess.check_output([str(vim), '--version']).startswith(b'VIM - Vi IMproved 8.2 ')
paths = [vim, binary, decoder, Path(__file__)]
fingerprints = {str(f): {'sha256': hashlib.sha256(f.read_bytes()).hexdigest(), 'mode': f.stat().st_mode} for f in paths}
units = [('unicode', b'u00ff', b'\xc3\xbf'), ('surrogate', b'ud800', b'\xed\xa0\x80'), ('above', b'U00110000', b'\xf4\x90\x80\x80'), ('five', b'U00200000', b'\xf8\x88\x80\x80\x80'), ('six', b'U7fffffff', b'\xfd\xbf\xbf\xbf\xbf\xbf')]
rows = []

def run(mode, literal, unit, native):
    with tempfile.TemporaryDirectory(prefix='rv-filename-syntax-main-') as directory:
        base = Path(directory)
        source = base / os.fsdecode(b'input' + unit if mode == 'pattern' else b'input')
        target = base / os.fsdecode(b'inputX' if mode == 'pattern' else unit)
        saved = base / 'saved'
        state = base / 'child-state.json'
        child = base / 'child.py'
        original = b'alpha\nnext\nlast\n'
        contents = b'FILE_MARKER\n'
        source.write_bytes(original)
        target.write_bytes(contents)
        child.write_text('import os,json,sys\nfrom pathlib import Path\nPath("child-state.json").write_text(json.dumps({"args":[list(os.fsencode(a))for a in sys.argv[1:]],"tty":[os.isatty(i)for i in range(3)]}))\n')
        token = b'%:t:s/' + b'\x16' + literal + b'/X/' if mode == 'pattern' else b'%:t:s/input/' + b'\x16' + literal + b'/'
        command = b':!/usr/bin/python3 ' + os.fsencode(child) + b' ' + token + b':S\r' if mode == 'shell' else (b':edit ' if mode == 'edit' else b':write! ') + token + b'\r'
        (master, slave) = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        raw = bytearray()
        events = []
        frames = []

        def own():
            resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)
        args = ([str(vim), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else [str(binary), '-u', 'NONE']) + [str(source)]
        process = subprocess.Popen(args, cwd=base, stdin=slave, stdout=slave, stderr=slave, preexec_fn=own, env={**os.environ, 'HOME': directory, 'TERM': 'xterm-256color', 'SHELL': '/bin/sh'})

        def pump(seconds):
            end = time.monotonic() + seconds
            while time.monotonic() < end:
                if select.select([master], [], [], min(0.02, max(0, end - time.monotonic())))[0]:
                    try:
                        raw.extend(os.read(master, 65536))
                    except OSError as error:
                        if error.errno == errno.EIO:
                            break
                        raise

        def screen():
            value = json.loads(subprocess.check_output([str(decoder), '--full'], input=bytes(raw), timeout=10))
            return {'cursor': value['cursor'], 'rows': [''.join(row).rstrip().replace(directory, '<root>') for row in value['grid']]}

        def wait(predicate):
            end = time.monotonic() + 10
            while not predicate():
                if process.poll() is not None:
                    assert predicate(), (mode, native, screen())
                    return
                assert time.monotonic() < end, (mode, native, screen())
                pump(0.02)

        def send(data):
            events.append({'input': list(data), 'offset': len(raw)})
            os.write(master, data)

        def capture(phase):
            frames.append({'phase': phase, 'screen': screen()})
        try:
            wait(lambda : screen()['rows'][0].startswith('alpha'))
            pump(0.1)
            capture('initial')
            send(command)
            if mode == 'shell':
                wait(lambda : state.exists() and any(('Press ENTER' in row for row in screen()['rows'])))
            elif mode == 'edit':
                wait(lambda : screen()['rows'][0].startswith('FILE_MARKER'))
            else:
                wait(lambda : target.read_bytes() == original)
                wait(lambda : any(('written' in row for row in screen()['rows'])))
            pump(0.12)
            acks = []
            while any(('Press ENTER' in row for row in screen()['rows'])):
                assert len(acks) < 10
                acks.append(screen())
                send(b'\r')
                pump(0.12)
            send(b'\x0c')
            pump(0.15)
            capture('after-command')
            send(b'iQ\x1b')
            pump(0.15)
            send(b'\x0c')
            pump(0.15)
            capture('after-edit')
            send(b':w! saved\r:q!\r')
            wait(lambda : process.poll() is not None)
            value = {'frames': frames, 'acks': acks, 'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before, 'source': list(source.read_bytes()), 'target': list(target.read_bytes()), 'saved': list(saved.read_bytes()), 'child': json.loads(state.read_text()) if state.exists() else None, 'events': events, 'raw': list(raw), 'command': list(command)}
            expected_saved = b'Q' + (contents if mode == 'edit' else original)
            expected_target = original if mode in ['write', 'pattern'] else contents
            assert value['exit'] == 0 and value['restored'] and (bytes(value['source']) == original) and (bytes(value['target']) == expected_target) and (bytes(value['saved']) == expected_saved), value
            if mode == 'shell':
                assert value['child'] == {'args': [list(unit)], 'tty': [True] * 3}, value['child']
            return value
        except BaseException:
            output.with_name(output.stem + '-unexpected.json').write_text(json.dumps({'mode': mode, 'native': native, 'literal': list(literal), 'unit': list(unit), 'frames': frames, 'events': events, 'raw': list(raw), 'screen': screen(), 'previous': rows}, indent=2))
            raise
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)
for (name, literal, unit) in units:
    for mode in ['write', 'edit', 'shell', 'pattern']:
        row = {'name': name, 'mode': mode, 'literal': list(literal), 'unit': list(unit)}
        for (side, native) in [('native', True), ('rust', False)]:
            row[side] = run(mode, literal, unit, native)
            output.write_text(json.dumps({'fingerprints': fingerprints, 'rows': rows + [row]}))
        fields = ['frames', 'acks', 'exit', 'restored', 'source', 'target', 'saved', 'child']
        row['differences'] = [field for field in fields if row['native'][field] != row['rust'][field]]
        rows.append(row)
        output.write_text(json.dumps({'fingerprints': fingerprints, 'rows': rows}))
        print(name, mode, row['differences'], flush=True)
assert len(rows) == 20 and (not any((row['differences'] for row in rows)))
assert all((hashlib.sha256(Path(f).read_bytes()).hexdigest() == v['sha256'] and Path(f).stat().st_mode == v['mode'] for (f, v) in fingerprints.items()))
