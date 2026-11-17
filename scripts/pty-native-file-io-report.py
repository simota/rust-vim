#!/usr/bin/env python3
"""元byte file名のread/write/editと逆順範囲・global・readonly・診断付き読込とprint交互実行・DOS形式・折返しread・bar継続の177対を実Vim/Mainで比較する。"""
from pathlib import Path
import errno, fcntl, hashlib, json, os, pty, resource, select, struct, subprocess, shutil, tempfile, termios, time
ROOT = Path(__file__).resolve().parents[1]
OUTPUT = Path(os.environ.get('RV_NATIVE_FILE_IO_REPORT_OBSERVATIONS', ROOT / 'target/native-file-io-report-pty.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
VIM = Path(os.environ.get('RV_REFERENCE_VIM', shutil.which('vim'))).resolve()
BIN = Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve()
SCREEN = ROOT / 'target/debug/examples/command-wrap-screen'
VERSION = subprocess.check_output([str(VIM), '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ') and '+arabic' in VERSION
UNITS = [('ascii', b'A'), ('ff', b'\xff'), ('unicode', b'\xc3\xbf'), ('surrogate', bytes.fromhex('eda080')), ('above', bytes.fromhex('f4908080')), ('five', bytes.fromhex('f888808080')), ('six', bytes.fromhex('fdbfbfbfbfbf')), ('overlong-a', bytes.fromhex('c181')), ('overlong-nul', bytes.fromhex('c080')), ('control', b'\x01'), ('c1', bytes.fromhex('c280')), ('mark', '́'.encode()), ('arabic', 'بلا'.encode()), ('wide', '日'.encode())]
paths = [VIM, BIN, SCREEN, Path(__file__)]
fingerprints = {str(f): {'sha256': hashlib.sha256(f.read_bytes()).hexdigest(), 'mode': f.stat().st_mode} for f in paths}
results = []

def run(unit, cols, long, native, mode, reverse, context):
    with tempfile.TemporaryDirectory(prefix='rv-native-file-report-') as directory:
        root = Path(directory)
        source = root / os.fsdecode(b'input' + (b'a' * 65 if long else b'') + unit + b'tail')
        original = b'alpha\r\nnext\r\nlast\r\n' if context.endswith('-dos') else b'alpha\nnext\nlast\n'
        source.write_bytes(original)
        saved = root / 'saved'
        (master, slave) = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, cols, 0, 0))
        before = termios.tcgetattr(slave)
        raw = bytearray()
        events = []

        def own():
            resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)
        process = subprocess.Popen(([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else [str(BIN), '-u', 'NONE']) + [str(source)], cwd=ROOT, stdin=slave, stdout=slave, stderr=slave, preexec_fn=own, env={**os.environ, 'HOME': directory, 'TERM': 'xterm-256color'})

        def pump(duration):
            end = time.monotonic() + duration
            while time.monotonic() < end:
                if select.select([master], [], [], min(0.02, max(0, end - time.monotonic())))[0]:
                    try:
                        raw.extend(os.read(master, 65536))
                    except OSError as e:
                        if e.errno == errno.EIO:
                            break
                        raise

        def screen():
            value = json.loads(subprocess.check_output([str(SCREEN)], input=json.dumps([list(raw), [[0, 24, cols]]]).encode(), timeout=10))
            return {'cursor': value['cursor'], 'rows': [''.join(row).rstrip().replace(directory, '<root>') for row in value['grid']]}

        def send(data):
            events.append({'bytes': list(data), 'offset': len(raw)})
            os.write(master, data)
        try:
            end = time.monotonic() + 10
            while not (screen()['rows'][0] == 'alpha' and (not termios.tcgetattr(slave)[3] & termios.ISIG)):
                assert process.poll() is None and time.monotonic() < end, (unit, cols, native, screen())
                pump(0.02)
            pump(0.1)
            initial = screen()
            if 'readonly' in context:
                send(b':set ro\r')
            repeated = context in ['global-repeat', 'global-read-print', 'global-print-read']
            if context.startswith('tail-'):
                command = b':$read %|' + {'query': b'set number?', 'print': b'1print', 'unknown': b'NoSuchCommand'}[context.rsplit('-', 1)[-1]]
            elif repeated:
                command = {'global-repeat': b':g/^/read %', 'global-read-print': b':g/^/read %|print', 'global-print-read': b':g/^/print|read %'}[context]
            elif context.startswith('wrapped'):
                command = b':' + b' ' * 85 + b'$read %'
            elif context.startswith('global'):
                command = b':g/^alpha$/3read %'
            else:
                command = ({'read': b':3,1read %', 'write': b':3,1write!'} if reverse else {'read': b':$read %', 'write': b':write!', 'edit': b':edit! %'})[mode]
            if 'diagnostic' in context:
                command += br':s/\(/X/'
            if context.endswith('-bar'):
                command += b'|set number'
            send(command)
            end = time.monotonic() + 10
            while screen()['rows'][-1] != command.decode()[len(command) // cols * cols:]:
                assert process.poll() is None and time.monotonic() < end, (mode, native, screen())
                pump(0.02)
            entered = screen()
            send(b'\r')
            end = time.monotonic() + 10
            question = None
            if reverse:
                while not any(('Backwards range given' in row for row in screen()['rows'])):
                    assert process.poll() is None and time.monotonic() < end, (mode, native, screen())
                    pump(0.02)
                question = screen()
                send(b'y')
                end = time.monotonic() + 10
            caption = '9 more lines' if repeated else ('written' if mode == 'write' else f'3L, {len(original)}B')
            def report_ready():
                view = screen()
                if context.startswith('tail-'):
                    return any('Press ENTER' in row for row in view['rows'])
                if context.endswith('-bar'):
                    return any('Press ENTER' in row for row in view['rows']) or view['rows'][3] == '  4 alpha'
                return any(caption in row for row in view['rows']) and (reverse or mode != 'read' or context.startswith(('global', 'wrapped')) or 'diagnostic' in context or view['rows'][3] == 'alpha')
            while not report_ready():
                assert process.poll() is None and time.monotonic() < end, (mode, native, screen())
                pump(0.02)
            pump(0.1)
            report = screen()
            acks = []
            while any(('Press ENTER' in row for row in screen()['rows'])):
                assert len(acks) < 10
                acks.append(screen())
                send(b'\r')
                pump(0.1)
            acknowledged = screen()
            send(b'l')
            pump(0.1)
            moved = screen()
            send(b'\x0c')
            pump(0.1)
            redrawn = screen()
            send(b':wq! ' + os.fsencode(saved) + b'\r')
            end = time.monotonic() + 10
            while process.poll() is None:
                assert time.monotonic() < end, screen()
                pump(0.02)
            result = {'initial': initial, 'entered': entered, 'question': question, 'report': report, 'acks': acks, 'acknowledged': acknowledged, 'saved': list(saved.read_bytes()), 'moved': moved, 'redrawn': redrawn, 'source': list(source.read_bytes()), 'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before, 'raw': list(raw), 'events': events}
            expected_saved = b''.join(line + b'\n' + original for line in original.splitlines()) if repeated else original * (2 if mode == 'read' else 1)
            assert result['source'] == list(original) and result['exit'] == 0 and result['restored'] and bytes(result['saved']) == expected_saved
            return result
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)
for (name, unit) in UNITS:
    cases = [('read', False, 'ordinary'), ('write', False, 'ordinary'), ('edit', False, 'ordinary'), ('read', True, 'ordinary'), ('write', True, 'ordinary'), ('read', False, 'readonly'), ('read', False, 'global'), ('read', False, 'global-readonly'), ('read', False, 'readonly-diagnostic'), ('read', False, 'global-readonly-diagnostic')]
    if name in ['ascii', 'ff', 'five']:
        cases.extend([('read', False, 'global-repeat'), ('read', False, 'global-read-print'), ('read', False, 'global-print-read')])
    if name == 'ascii':
        cases.extend([('read', False, context) for context in ['tail-query', 'tail-print', 'tail-unknown', 'tail-readonly-query', 'tail-readonly-print', 'tail-readonly-unknown']])
        cases.extend([('read', False, 'global-dos'), ('read', False, 'global-readonly-dos'), ('read', False, 'readonly-diagnostic-dos'), ('read', False, 'global-readonly-diagnostic-dos')])
    if name in ['ascii', 'ff', 'five']:
        cases.extend([('read', False, 'wrapped'), ('read', False, 'wrapped-readonly')])
        cases.extend([('read', False, 'wrapped-bar'), ('read', False, 'wrapped-readonly-bar')])
        cases.extend([('read', False, 'short-bar'), ('read', False, 'short-readonly-bar')])
    for (mode, reverse, context) in cases:
        (cols, long) = (80, False)
        row = {'name': name, 'unit': list(unit), 'cols': cols, 'long': long, 'mode': mode, 'reverse': reverse, 'readonly': 'readonly' in context, 'context': context}
        for (side, native) in [('native', True), ('rust', False)]:
            row[side] = run(unit, cols, long, native, mode, reverse, context)
            OUTPUT.write_text(json.dumps({'fingerprints': fingerprints, 'rows': results + [row]}))
        row['differences'] = [key for key in ['initial', 'entered', 'question', 'report', 'acks', 'acknowledged', 'moved', 'redrawn', 'source', 'saved', 'exit', 'restored'] if row['native'][key] != row['rust'][key]]
        results.append(row)
        OUTPUT.write_text(json.dumps({'fingerprints': fingerprints, 'rows': results}))
        print(name, mode, reverse, context, row['differences'], row['native']['report']['rows'][-1], flush=True)
assert len(results) == 177
assert all((hashlib.sha256(Path(f).read_bytes()).hexdigest() == v['sha256'] and Path(f).stat().st_mode == v['mode'] for (f, v) in fingerprints.items()))
print('differences', sum((bool(row['differences']) for row in results)), flush=True)
assert not any((row['differences'] for row in results))
