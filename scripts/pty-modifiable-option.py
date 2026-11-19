#!/usr/bin/env python3
"""modifiableの拒否・読込・保存・終了と端末復元を実PTYでVimへ照合する。"""
from pathlib import Path
import os, json, subprocess, tempfile, pty, fcntl, termios, struct, select, time, errno, hashlib, shutil
ROOT = Path(__file__).resolve().parents[1]
MAIN = ROOT / 'target/debug/rust-vim'
SCREEN = ROOT / 'target/debug/examples/command-screen'
VIM = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
OUTPUT = Path(os.environ.get('RV_MODIFIABLE_PTY_OBSERVATIONS', ROOT / 'target/modifiable-option-pty.json'))

def sig(f):
    return {'sha256': hashlib.sha256(f.read_bytes()).hexdigest(), 'mode': f.stat().st_mode}
before = {str(f): sig(f) for f in [MAIN, SCREEN, VIM, Path(__file__)]}
rows = []
CASES = ['normal-refusal', 'visual-refusal', 'undo-history', 'read-child', 'filter-child', 'scopes', 'write', 'empty-read']
CASES += ['undo-reverse-yes', 'undo-reverse-no', 'undo-reverse-noma-yes', 'undo-reverse-noma-no']
E21 = "E21: Cannot make changes, 'modifiable' is off"
try:
    with tempfile.TemporaryDirectory(prefix='rv-modifiable-pty-') as directory:
        for case in CASES:
            row = {'case': case}
            rows.append(row)
            for side in ['native', 'rust']:
                d = Path(directory) / (case + '-' + side)
                d.mkdir()
                body = d / 'body'
                body.write_bytes(b'AB\n')
                (d / 'other').write_bytes(b'XYZ\n')
                (d / 'child').write_text("printf started > child-started\nprintf 'CHILD\\n'\n")
                (master, slave) = pty.openpty()
                fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
                initial = termios.tcgetattr(slave)
                raw = bytearray()
                snapshots = []
                argv = [str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-c', 'set nofixeol'] if side == 'native' else [str(MAIN), '-u', 'NONE']
                proc = subprocess.Popen(argv + ['body'], cwd=d, env={**os.environ, 'LC_ALL': 'C.UTF-8', 'LANGUAGE': 'C', 'TERM': 'xterm-256color'}, stdin=slave, stdout=slave, stderr=slave)

                def pump():
                    if select.select([master], [], [], 0.02)[0]:
                        try:
                            raw.extend(os.read(master, 65536))
                        except OSError as e:
                            if e.errno != errno.EIO:
                                raise

                def view():
                    x = json.loads(subprocess.check_output([str(SCREEN), '--full'], input=bytes(raw), timeout=5))
                    return [''.join(r).rstrip() for r in x['grid']]

                def wait(predicate):
                    end = time.monotonic() + 10
                    while not predicate():
                        if proc.poll() is not None:
                            assert predicate(), (case, side, bytes(raw[-1000:]))
                            return
                        assert time.monotonic() < end, (case, side, bytes(raw[-1000:]))
                        pump()

                def query(enabled, scope=''):
                    os.write(master, b':set ff?\r')
                    wait(lambda : 'fileformat=' in view()[-1])
                    os.write(master, (':set' + scope + ' ma?\r').encode())
                    expected = 'modifiable' if enabled else 'nomodifiable'
                    wait(lambda : view()[-1].strip() == expected)
                    frame = json.loads(subprocess.check_output([str(SCREEN), '--full'], input=bytes(raw), timeout=5))
                    snapshots.append({'scope': scope, 'modifiable': enabled, 'text': view()[:23], 'cursor': frame['cursor'], 'screen': view()})

                def refuse(command):
                    os.write(master, command)
                    wait(lambda : E21 in '\n'.join(view()))
                    diagnostic = next(line.strip() for line in view() if E21 in line)
                    snapshots.append({'diagnostic': diagnostic, 'screen': view()})
                    assert diagnostic == E21, (case, side, diagnostic)
                    assert body.read_bytes() == b'AB\n' and not (d / 'child-started').exists()
                    if case == 'filter-child':
                        wait(lambda : 'Press ENTER or type command to continue' in '\n'.join(view()))
                        os.write(master, b'\r')
                        wait(lambda : 'Press ENTER or type command to continue' not in '\n'.join(view()))
                    query(False)

                try:
                    wait(lambda : view()[0].startswith('AB'))
                    if case == 'scopes':
                        os.write(master, b':setglobal noma\r')
                        query(True)
                        query(False, 'global')
                        os.write(master, b':enew!\r')
                        query(False)
                        refuse(b'i')
                    elif case == 'write':
                        os.write(master, b'A1\x1b:set noma\r')
                        query(False)
                        os.write(master, b':w\r')
                        wait(lambda : 'written' in '\n'.join(view()))
                        query(False)
                    elif case.startswith('undo-reverse-'):
                        enabled = 'noma' not in case
                        accepted = case.endswith('-yes')
                        os.write(master, b'A1\x1bA2\x1bA3\x1bA4\x1b')
                        if not enabled:
                            os.write(master, b':set noma\r')
                        query(enabled)
                        os.write(master, b':2,1undo | set nu\r')
                        wait(lambda : 'Backwards range given, OK to swap' in '\n'.join(view()))
                        snapshots.append({'question': view()[-1].strip(), 'screen': view()})
                        os.write(master, b'y' if accepted else b'n')
                        if accepted:
                            wait(lambda : 'Press ENTER or type command to continue' in '\n'.join(view()))
                            if not enabled:
                                diagnostic = next(line.strip() for line in view() if E21 in line)
                                assert diagnostic == E21
                                snapshots.append({'diagnostic': diagnostic, 'screen': view()})
                            os.write(master, b'\r')
                            wait(lambda : 'Press ENTER or type command to continue' not in '\n'.join(view()))
                        query(enabled)
                        os.write(master, b':write! copy\r')
                        wait(lambda : 'written' in '\n'.join(view()))
                        expected_copy = b'AB123\n' if accepted and enabled else b'AB1234\n'
                        assert (d / 'copy').read_bytes() == expected_copy
                        query(enabled)
                    elif case == 'empty-read':
                        os.write(master, b':enew!\r:set noma\r')
                        query(False)
                        refuse(b':read other\r')
                        os.write(master, b':set ma\r')
                        query(True)
                        os.write(master, b':read other\r')
                        wait(lambda : view()[1] == 'XYZ')
                        os.write(master, b':write! copy\r')
                        wait(lambda : 'written' in '\n'.join(view()))
                        assert (d / 'copy').read_bytes() == b'\nXYZ\n'
                    else:
                        if case == 'undo-history':
                            os.write(master, b'A1\x1b:set noma\r')
                        else:
                            os.write(master, b':set noma\r')
                        query(False)
                        if case == 'normal-refusal':
                            for command in [b'i', b'x', b'dd', b'gUU', b'yy', b'p']:
                                if command == b'yy':
                                    os.write(master, command)
                                    query(False)
                                else:
                                    refuse(command)
                        elif case == 'visual-refusal':
                            for command in [b'vd', b'vc', b'vu']:
                                refuse(command)
                        elif case == 'undo-history':
                            refuse(b'u')
                            os.write(master, b':earlier 1\r')
                            query(False)
                            assert view()[0] == 'AB'
                            os.write(master, b':later 1\r')
                            query(False)
                            assert view()[0] == 'AB1'
                        elif case == 'read-child':
                            refuse(b':read !sh child\r')
                        elif case == 'filter-child':
                            refuse(b':%!sh child\r')
                    os.write(master, b':q!\r')
                    wait(lambda : proc.poll() is not None)
                    expected = b'AB1\n' if case == 'write' else b'AB\n'
                    actual = {'exit': proc.wait(), 'saved': list(body.read_bytes()),
                              'copy': list((d / 'copy').read_bytes()) if (d / 'copy').exists() else None,
                              'child_started': (d / 'child-started').exists(),
                              'restored': termios.tcgetattr(slave) == initial, 'snapshots': snapshots, 'raw': list(raw)}
                    row[side] = actual
                    assert actual['exit'] == 0 and actual['restored'] and (bytes(actual['saved']) == expected), (case, side, actual)
                    assert not actual['child_started']
                finally:
                    if side not in row:
                        row[side] = {'snapshots': snapshots, 'raw': list(raw), 'last_screen': view(),
                                     'child_started': (d / 'child-started').exists(),
                                     'saved': list(body.read_bytes()), 'exit': proc.poll()}
                    if proc.poll() is None:
                        proc.kill()
                        proc.wait()
                    os.close(master)
                    os.close(slave)
            assert all(row['native'][field] == row['rust'][field] for field in ['saved', 'copy', 'child_started']), row
            assert [{k:v for k,v in snap.items() if k != 'screen'} for snap in row['native']['snapshots']] == [{k:v for k,v in snap.items() if k != 'screen'} for snap in row['rust']['snapshots']], row
            print(case, 'Main/Native refusal/read/save/quit/termios matched', flush=True)
finally:
    errors = [n for (n, v) in before.items() if sig(Path(n)) != v]
    OUTPUT.write_text(json.dumps({'cases': len(rows), 'expected_cases': len(CASES), 'observations': rows, 'integrity_errors': errors}, ensure_ascii=False, indent=2))
    assert not errors
