#!/usr/bin/env python3
"""modifiedの照会・保存・終了と端末復元を実PTYでVimへ照合する。"""
from pathlib import Path
import os, json, subprocess, tempfile, pty, fcntl, termios, struct, select, time, errno, hashlib, shutil
ROOT = Path(__file__).resolve().parents[1]
MAIN = ROOT / 'target/debug/rust-vim'
SCREEN = ROOT / 'target/debug/examples/command-screen'
VIM = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
OUTPUT = Path(os.environ.get('RV_MODIFIED_PTY_OBSERVATIONS', ROOT / 'target/modified-option-pty.json'))

def sig(f):
    return {'sha256': hashlib.sha256(f.read_bytes()).hexdigest(), 'mode': f.stat().st_mode}
before = {str(f): sig(f) for f in [MAIN, SCREEN, VIM, Path(__file__)]}
rows = []
CASES = ['clear-and-quit', 'force-and-refuse', 'undo-redo', 'metadata-baseline', 'scopes', 'force-write', 'clear-write']
try:
    with tempfile.TemporaryDirectory(prefix='rv-modified-pty-') as directory:
        for case in CASES:
            row = {'case': case}
            rows.append(row)
            for side in ['native', 'rust']:
                d = Path(directory) / (case + '-' + side)
                d.mkdir()
                body = d / 'body'
                body.write_bytes(b'AB\n')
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

                def query(modified, scope=''):
                    os.write(master, b':set ff?\r')
                    wait(lambda : 'fileformat=' in view()[-1])
                    os.write(master, (':set' + scope + ' mod?\r').encode())
                    expected = 'modified' if modified else 'nomodified'
                    wait(lambda : view()[-1].strip() == expected)
                    snapshots.append({'scope': scope, 'modified': modified, 'screen': view()})
                try:
                    wait(lambda : view()[0].startswith('AB'))
                    if case == 'clear-and-quit':
                        os.write(master, b'A1\x1b:set nomodified\r')
                        query(False)
                        assert view()[0].startswith('AB1')
                        os.write(master, b':q\r')
                    elif case in ['force-and-refuse', 'metadata-baseline']:
                        os.write(master, b':set mod\r' if case == 'force-and-refuse' else b':set ff=dos\r:set nomodified\r:set ff=unix\r')
                        query(True)
                        os.write(master, b':q\r')
                        marker = 'E37:' if side == 'native' else '未保存の変更'
                        wait(lambda : marker in '\n'.join(view()))
                        assert proc.poll() is None and body.read_bytes() == b'AB\n'
                        row[side + '_refused'] = True
                        os.write(master, b':q!\r')
                    elif case == 'undo-redo':
                        os.write(master, b'A1\x1b:set nomodified\r')
                        query(False)
                        os.write(master, b'u')
                        query(False)
                        assert view()[0].startswith('AB') and (not view()[0].startswith('AB1'))
                        os.write(master, b'\x12')
                        query(False)
                        assert view()[0].startswith('AB1')
                        os.write(master, b':q\r')
                    elif case == 'scopes':
                        os.write(master, b':setglobal mod\r')
                        query(False)
                        query(True, 'global')
                        os.write(master, b':setlocal mod<\r')
                        query(True)
                        os.write(master, b':setlocal nomod\r')
                        query(False)
                        query(True, 'global')
                        os.write(master, b':enew!\r')
                        query(False)
                        os.write(master, b':q\r')
                    else:
                        os.write(master, b':set mod\r' if case == 'force-write' else b'A1\x1b:set nomodified\r')
                        query(case == 'force-write')
                        os.write(master, b':w\r')
                        wait(lambda : 'written' in '\n'.join(view()))
                        query(False)
                        os.write(master, b':q\r')
                    wait(lambda : proc.poll() is not None)
                    expected = b'AB1\n' if case == 'clear-write' else b'AB\n'
                    actual = {'exit': proc.wait(), 'saved': list(body.read_bytes()), 'restored': termios.tcgetattr(slave) == initial, 'snapshots': snapshots, 'raw': list(raw)}
                    row[side] = actual
                    assert actual['exit'] == 0 and actual['restored'] and (bytes(actual['saved']) == expected), (case, side, actual)
                finally:
                    if proc.poll() is None:
                        proc.kill()
                        proc.wait()
                    os.close(master)
                    os.close(slave)
            assert row['native']['saved'] == row['rust']['saved'], row
            print(case, 'Main/Native flags/save/quit/termios matched', flush=True)
finally:
    errors = [n for (n, v) in before.items() if sig(Path(n)) != v]
    OUTPUT.write_text(json.dumps({'cases': len(rows), 'expected_cases': len(CASES), 'observations': rows, 'integrity_errors': errors}, ensure_ascii=False, indent=2))
    assert not errors
