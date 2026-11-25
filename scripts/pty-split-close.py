#!/usr/bin/env python3
"""分割を実端末で開き、保存して閉じるまでVim 8.2と比較する。"""
import errno
import fcntl
import json
import os
from pathlib import Path
import pty
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
DECODER = ROOT / 'target/debug/examples/command-screen'
VIM = os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')
OUTPUT = Path(os.environ.get('RV_SPLIT_CLOSE_OBSERVATIONS', ROOT / 'target/pty-split-close.json'))
CASES = (
    ('split other', ((0, 0, 80, 11), (0, 12, 80, 10))),
    ('vsplit other', ((0, 0, 40, 22), (41, 0, 39, 22))),
    ('3split other', ((0, 0, 80, 3), (0, 4, 80, 18))),
    ('20vsplit other', ((0, 0, 20, 22), (21, 0, 59, 22))),
)

def observe(command, areas, native):
    with tempfile.TemporaryDirectory(prefix='rv-m4-pty-') as directory:
        root = Path(directory)
        source = root / 'source'
        target = root / 'other'
        source.write_bytes(b'one\ntwo\nthree\n')
        target.write_bytes(b'four\nfive\nsix\n')
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH',24,80,0,0))
        original = termios.tcgetattr(slave)
        argv = ([VIM,'-Nu','NONE','-N','-n','-i','NONE'] if native
                else [ROOT/'target/debug/rust-vim','-u','NONE'])
        child = subprocess.Popen([*argv,'source'], cwd=root, stdin=slave, stdout=slave, stderr=slave,
                                 env={**os.environ, 'TERM':'xterm-256color', 'HOME':directory, 'LC_ALL':'C.UTF-8'})
        raw = bytearray()

        def receive():
            if select.select([master], [], [], .05)[0]:
                try: raw.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO or child.poll() is None:
                        raise

        def screen():
            return json.loads(subprocess.check_output([DECODER,'--full'], input=bytes(raw), timeout=5))

        def expected_at(grid, area, text):
            col,row,_,_ = area
            return ''.join(grid[row][col:col+len(text)]) == text

        def await_screen(predicate):
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and child.poll() is None:
                receive()
                if predicate(screen()):
                    for _ in range(3):
                        receive()
                    return screen()
            raise AssertionError((command, native, screen()))

        try:
            await_screen(lambda value: ''.join(value['grid'][0]).startswith('one'))
            os.write(master, (':' + command + '\r').encode())
            image = await_screen(lambda value:
                expected_at(value['grid'], areas[0], 'four') and
                expected_at(value['grid'], areas[1], 'one'))
            body = []
            for col,row,width,height in areas:
                body.append([line[col:col+width] for line in image['grid'][row:row+height]])
            os.write(master,b'iZ')
            await_screen(lambda value: expected_at(value['grid'], areas[0], 'Zfour'))
            os.write(master,b'\x1b')
            deadline = time.monotonic()+1.2
            while time.monotonic()<deadline:
                receive()
            os.write(master,b':wq\r')
            deadline = time.monotonic()+10
            while target.read_bytes() != b'Zfour\nfive\nsix\n':
                assert time.monotonic()<deadline, (command,native,screen())
                receive()
            closed = await_screen(lambda value:
                ''.join(value['grid'][0]).startswith('one') and
                not any('four' in ''.join(row) for row in value['grid'][:23]))
            assert child.poll() is None
            os.write(master,b':q!\r')
            assert child.wait(timeout=10)==0
            assert termios.tcgetattr(slave)==original
            assert source.read_bytes()==b'one\ntwo\nthree\n'
            return dict(body=body, cursor=image['cursor'], grid=image['grid'], closed_body=closed['grid'][:23], closed_cursor=closed['cursor'])
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)

observations=[]
for command, areas in CASES:
    native=observe(command,areas,True)
    rust=observe(command,areas,False)
    differences=[key for key in ('body','cursor','closed_body','closed_cursor') if native[key]!=rust[key]]
    observations.append(dict(command=command, native=native, rust=rust, differences=differences))
    print(command, differences, flush=True)
    OUTPUT.write_text(json.dumps(observations))
assert not any(row['differences'] for row in observations)
