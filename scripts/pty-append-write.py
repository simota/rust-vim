#!/usr/bin/env python3
"""固定Vimと実端末で追記の表示、保存バイト、modifiedを照合する。"""
import errno
import fcntl
import json
import os
from pathlib import Path
import pty
import select
import shutil
import stat
import struct
import subprocess
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
BIN = Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve()
SCREEN = Path(os.environ.get('RV_COMMAND_SCREEN', ROOT / 'target/debug/examples/command-screen')).resolve()
OUTPUT = Path(os.environ.get('RV_APPEND_WRITE_OBSERVATIONS', ROOT / 'target/append-write-pty.json'))
BODY = b'alpha\nbeta\n'
PREFIX = b'prefix\x00'
EDITED = b'Xalpha\nbeta\n'
NEW = b'Xalpha\n'
BOM = b'\xef\xbb\xbf'
CASES = [
    ('alternate', 'w >> out', 'appended', PREFIX, BODY, PREFIX + EDITED),
    ('adjacent', 'w>>out', 'appended', PREFIX, BODY, PREFIX + EDITED),
    ('same-file', 'w >>', 'appended', PREFIX, BODY + EDITED, PREFIX),
    ('same-percent-range', '2w >> %', 'appended', PREFIX, BODY + b'beta\n', PREFIX),
    ('range', '1w >> out', 'appended', PREFIX, BODY, PREFIX + NEW),
    ('missing', 'w >> out', 'E212:', None, BODY, None),
    ('force-create', 'w! >> out', 'appended', None, BODY, EDITED),
    ('force-create-group', 'w! >> out', 'appended', None, BODY, EDITED),
    ('force-create-private', 'w! >> out', 'appended', None, BODY, EDITED),
    ('directory', 'w >> out', 'E502:', 'directory', BODY, 'directory'),
    ('force-directory', 'w! >> out', 'E502:', 'directory', BODY, 'directory'),
    ('dos', 'w ++ff=dos >> out', 'appended', PREFIX, BODY, PREFIX + b'Xalpha\r\nbeta\r\n'),
    ('noeol', 'set binary noeol | w >> out', 'appended', PREFIX, BODY, PREFIX + EDITED[:-1]),
    ('environment', 'w >> $RV_APPEND_OUT', 'appended', PREFIX, BODY, PREFIX + EDITED),
    ('literal-exclamation', 'w! >> !out', 'appended', None, BODY, EDITED),
    ('literal-arrow', 'w! >> >out', 'appended', None, BODY, EDITED),
    ('wq-literal-filename', 'wq >> out', 'E162:', None, BODY, EDITED),
    ('readonly-current', 'set readonly | w >>', 'E45:', PREFIX, BODY, PREFIX),
    ('forced-readonly-current', 'set readonly | w! >>', 'appended', PREFIX, BODY + EDITED, PREFIX),
    ('readonly-other', 'w >> out', 'E505:', PREFIX, BODY, PREFIX),
    ('forced-readonly-other', 'w! >> out', 'appended', PREFIX, BODY, PREFIX + EDITED),
    ('write-only-other', 'w >> out', 'appended', PREFIX, BODY, PREFIX + EDITED),
    ('bom-existing', 'w >> out', 'appended', b'', BOM + BODY, EDITED),
    ('bom-create', 'w! >> out', 'appended', None, BOM + BODY, BOM + EDITED),
    ('symlink', 'w >> out', 'appended', PREFIX, BODY, PREFIX + EDITED),
    ('hardlink', 'w >> out', 'appended', PREFIX, BODY, PREFIX + EDITED),
    ('bar', '1w >> out | 2w >> out', '1L, 5B appended', PREFIX, BODY, PREFIX + NEW + b'beta\n'),
    ('single-arrow', 'w > out', 'E494:', PREFIX, BODY, PREFIX),
]
assert subprocess.check_output([VIM, '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')


def observe(case, native):
    label, command, marker, initial_other, expected_source, expected_other = case
    umask = {'force-create-group': 0o002, 'force-create-private': 0o077}.get(label, 0o022)
    with tempfile.TemporaryDirectory(prefix='rv-append-write-') as directory:
        root = Path(directory)
        source = root / 'source'
        out = root / {'literal-exclamation': '!out', 'literal-arrow': '>out',
                      'wq-literal-filename': '>> out'}.get(label, 'out')
        out_reader = None
        source.write_bytes(BOM + BODY if label.startswith('bom-') else BODY)
        if initial_other == 'directory':
            out.mkdir()
        elif initial_other is not None:
            if label == 'symlink':
                (root / 'target').write_bytes(initial_other)
                out.symlink_to('target')
            elif label == 'hardlink':
                (root / 'target').write_bytes(initial_other)
                os.link(root / 'target', out)
            else:
                out.write_bytes(initial_other)
            if label in ('readonly-other', 'forced-readonly-other'):
                out.chmod(0o444)
            if label == 'write-only-other':
                out_reader = out.open('rb')
                out.chmod(0o200)
        before_source = source.stat()
        before_out = out.stat() if out.is_file() else None
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before_terminal = termios.tcgetattr(slave)

        def own_terminal():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        argv = [VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native else [str(BIN), '-i', 'NONE']
        child = subprocess.Popen(
            [*argv, 'source'], cwd=root, stdin=slave, stdout=slave, stderr=slave,
            preexec_fn=own_terminal, umask=umask,
            env={**os.environ, 'TERM': 'xterm-256color', 'LC_ALL': 'C.UTF-8', 'RV_APPEND_OUT': 'out'},
        )
        raw = bytearray()

        def state():
            value = json.loads(subprocess.check_output([SCREEN, '--full'], input=raw, timeout=10))
            return {'rows': [''.join(row).rstrip() for row in value['grid']], 'cursor': value['cursor']}

        def wait(until):
            deadline = time.monotonic() + 10
            while not until():
                if child.poll() is not None:
                    assert until(), (label, native, bytes(raw[-2500:]))
                    return
                assert time.monotonic() < deadline, (label, native, bytes(raw[-2500:]))
                if select.select([master], [], [], .02)[0]:
                    try:
                        raw.extend(os.read(master, 65536))
                    except OSError as error:
                        if error.errno != errno.EIO:
                            raise

        def other_bytes():
            if out_reader is not None:
                out_reader.seek(0)
                return list(out_reader.read())
            if out.is_dir():
                return 'directory'
            return list(out.read_bytes()) if out.exists() else None

        def settle_screen():
            deadline = time.monotonic() + 2
            while time.monotonic() < deadline and select.select([master], [], [], .05)[0]:
                raw.extend(os.read(master, 65536))
            return state()

        try:
            wait(lambda: state()['rows'][0] == 'alpha'
                 and not termios.tcgetattr(slave)[3] & termios.ISIG)
            os.write(master, b'iX\x1b')
            wait(lambda: state()['rows'][0] == 'Xalpha' and state()['cursor'] == [0, 0])
            os.write(master, (':' + command + '\r').encode())
            wanted = list(expected_other) if isinstance(expected_other, bytes) else expected_other
            wait(lambda: source.read_bytes() == expected_source and other_bytes() == wanted
                 and any(marker in row for row in state()['rows']))
            report = settle_screen()
            if 'Press ENTER' in report['rows'][-1]:
                os.write(master, b'\r')
                wait(lambda: not any('Press ENTER' in row for row in state()['rows']))
            os.write(master, b':set modified?\r')
            wait(lambda: state()['rows'][-1].strip() == 'modified')
            modified = settle_screen()
            os.write(master, b':q!\r')
            wait(lambda: child.poll() is not None)
            assert child.wait() == 0 and termios.tcgetattr(slave) == before_terminal
            assert source.stat().st_ino == before_source.st_ino
            assert source.read_bytes() == expected_source and other_bytes() == wanted
            if before_out:
                assert out.stat().st_ino == before_out.st_ino
                assert out.stat().st_mode == before_out.st_mode
            if label == 'symlink':
                assert out.is_symlink() and (root / 'target').read_bytes() == expected_other
            if label == 'hardlink':
                assert (root / 'target').read_bytes() == expected_other
            if label.startswith('force-create'):
                assert stat.S_IMODE(out.stat().st_mode) == 0o666 & ~umask
            return {'report': report, 'modified': modified, 'source': list(expected_source),
                    'destination': wanted, 'restored': True}
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)
            if out_reader is not None:
                out_reader.close()


results = []
for case in CASES:
    native = observe(case, True)
    rust = observe(case, False)
    different = [name for name in native if native[name] != rust[name]]
    results.append({'name': case[0], 'native': native, 'rust': rust, 'different': different})
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps(results, indent=2))
    print(case[0], different, flush=True)
assert len(results) == 28 and not any(row['different'] for row in results)
