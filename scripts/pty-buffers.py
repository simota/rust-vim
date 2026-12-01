#!/usr/bin/env python3
"""Vim 8.2とバッファ切り替え時の画面、保存内容、端末復元を照合する。"""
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
OUTPUT = Path(os.environ.get('RV_BUFFER_OBSERVATIONS', ROOT / 'target/pty-buffers.json'))
SOURCE = b'one\ntwo\nthree\n'
OTHER = b'four\nfive\nsix\n'
CASES = (
    ('number', 'buffer 1'),
    ('address', '1buffer'),
    ('pattern', 'buffer s?ur{ce,vey}'),
    ('refresh', 'buffer source'),
    ('split', 'buffer source'),
    ('force', 'buffer! source'),
    ('hidden', 'buffer source'),
    ('autowrite', 'buffer source'),
    ('startup-workflow', None),
    ('batch-workflow', None),
    ('argument-workflow', None),
    ('split-review', None),
    ('argument-cleanup', None),
    ('argument-batch-edit', None),
    ('argument-replacement', None),
    ('delete-to-unloaded-buffer', None),
    ('edit-loaded-in-another-window', None),
)


def observe(case, switch, native):
    with tempfile.TemporaryDirectory(prefix='rv-buf-') as directory:
        root = Path(directory)
        source, other = root / 'source', root / 'other'
        source.write_bytes(SOURCE)
        other.write_bytes(OTHER)
        files = ['source']
        if case in ('startup-workflow', 'argument-workflow', 'split-review', 'argument-cleanup'):
            (root / '未読 file').write_bytes(b'third file\n')
            files.extend(['other', '未読 file'])
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        original = termios.tcgetattr(slave)
        arguments = ([VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE'] if native
                     else [ROOT / 'target/debug/rust-vim', '-u', 'NONE'])
        child = subprocess.Popen(
            [*arguments, *files], cwd=root, stdin=slave, stdout=slave, stderr=slave,
            env={**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'LC_ALL': 'C.UTF-8'},
        )
        raw = bytearray()
        stage = 'initial screen'

        def receive():
            if select.select([master], [], [], .05)[0]:
                try:
                    raw.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO or child.poll() is None:
                        raise

        def screen():
            state = json.loads(subprocess.check_output([DECODER, '--full'], input=bytes(raw), timeout=5))
            state['lines'] = [''.join(row) for row in state['grid']]
            return state

        def await_screen(predicate):
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and child.poll() is None:
                receive()
                if predicate(screen()):
                    for _ in range(3):
                        receive()
                    return screen()
            state = screen()
            raise AssertionError((case, stage, native, state['lines'], state['cursor']))

        def command(text):
            nonlocal stage
            stage = text
            os.write(master, (':' + text + '\r').encode())

        def starts(first):
            return lambda state: state['lines'][0].startswith(first)

        def visible(state):
            return dict(body=state['grid'][:23], cursor=state['cursor'])

        def insert_prefix(key, result):
            os.write(master, b'i' + key)
            await_screen(starts(result))
            os.write(master, b'\x1b')
            await_screen(lambda state: '-- INSERT --' not in state['lines'][-1])

        try:
            await_screen(starts('one'))
            if case == 'edit-loaded-in-another-window':
                insert_prefix(b'Z', 'Zone')
                command('split other')
                await_screen(starts('four'))
                assert source.read_bytes() == SOURCE
                command('edit! ++ff=dos +2 source | delete | write')
                await_screen(lambda _: source.read_bytes() != SOURCE)
                assert source.read_bytes() == b'Zone\nthree\n', source.read_bytes()
                assert other.read_bytes() == OTHER
                command('qall')
                assert child.wait(timeout=10) == 0
                assert termios.tcgetattr(slave) == original
                return dict(source=source.read_bytes().decode(), other=other.read_bytes().decode())

            if case == 'delete-to-unloaded-buffer':
                command('badd other')
                command('bdelete | 2delete | write')
                await_screen(lambda _: other.read_bytes() == b'four\nsix\n')
                assert source.read_bytes() == SOURCE
                command('ls')
                listing = await_screen(lambda s: any('%a' in line and '"other"' in line
                                                     for line in s['lines']))
                assert all('"source"' not in line for line in listing['lines'])
                if 'Press ENTER' in listing['lines'][-1]:
                    os.write(master, b'\r')
                    await_screen(starts('four'))
                command('buffer #')
                await_screen(starts('one'))
                command('q')
                assert child.wait(timeout=10) == 0
                assert termios.tcgetattr(slave) == original
                return dict(source=source.read_bytes().decode(), other=other.read_bytes().decode())

            if case in ('argument-batch-edit', 'argument-replacement'):
                third = root / '未読 file'
                third.write_bytes(b'third file\n')
                cmd = 'args' if case == 'argument-replacement' else 'argedit'
                command(cmd + r' +2 other 未読\ file')
                await_screen(lambda s: starts('four')(s) and s['cursor'][1] == 1)
                os.write(master, b'iZ\x1b')
                await_screen(lambda s: any(line.startswith('Zfive') for line in s['lines']))
                command(r'snext 未読\ file' if case == 'argument-replacement' else 'snext')
                await_screen(lambda s: starts('third file')(s) and
                             any(line.startswith('Zfive') for line in s['lines']))
                command('wqall')
                assert child.wait(timeout=10) == 0
                assert termios.tcgetattr(slave) == original
                assert source.read_bytes() == SOURCE and third.read_bytes() == b'third file\n'
                assert other.read_bytes() == b'four\nZfive\nsix\n'
                return dict(other=other.read_bytes().decode())

            if case == 'argument-cleanup':
                insert_prefix(b'Z', 'Zone')
                command('argadd source | argdedupe | argdelete 未読* | snext')
                await_screen(lambda s: starts('four')(s) and
                             any(line.startswith('Zone') for line in s['lines']))
                command('first')
                await_screen(starts('Zone'))
                command('last')
                await_screen(starts('four'))
                command('wqall')
                assert child.wait(timeout=10) == 0
                assert termios.tcgetattr(slave) == original
                assert source.read_bytes() == b'Z' + SOURCE
                assert other.read_bytes() == OTHER
                return dict(source=source.read_bytes().decode(), other=other.read_bytes().decode())

            if case == 'split-review':
                insert_prefix(b'Z', 'Zone')
                command('snext +2')
                await_screen(lambda s: starts('four')(s) and s['cursor'][1] == 1
                             and any(line.startswith('Zone') for line in s['lines']))
                os.write(master, b'iY\x1b')
                await_screen(lambda s: any(line.startswith('Yfive') for line in s['lines']))
                command('update')
                await_screen(lambda _: other.read_bytes() == b'four\nYfive\nsix\n')
                assert source.read_bytes() == SOURCE
                command('sbmodified')
                await_screen(lambda s: starts('Zone')(s)
                             and any(line.startswith('Yfive') for line in s['lines']))
                command('wqall')
                assert child.wait(timeout=10) == 0
                assert termios.tcgetattr(slave) == original
                assert source.read_bytes() == b'Z' + SOURCE
                return dict(source=source.read_bytes().decode(), other=other.read_bytes().decode())

            if case == 'argument-workflow':
                added = root / 'extra file'
                added.write_bytes(b'added text\n')
                command('set hidden')
                insert_prefix(b'Z', 'Zone')
                command('args')
                listing = await_screen(lambda s: all(
                    any(name in line for line in s['lines'])
                    for name in ('[source]', 'other', '未読 file')))
                if 'Press ENTER' in listing['lines'][-1]:
                    os.write(master, b'\r')
                    await_screen(starts('Zone'))

                command('next')
                await_screen(starts('four'))
                command('sbuffer #')
                await_screen(lambda s: starts('Zone')(s)
                             and any(line.startswith('four') for line in s['lines'][1:]))
                insert_prefix(b'Y', 'YZone')
                assert source.read_bytes() == SOURCE
                command('only')
                command(r'$argadd extra\ file')
                command('2argdelete')
                command('2argument')
                await_screen(starts('third file'))
                command('last')
                await_screen(starts('added text'))
                command('wqall')
                assert child.wait(timeout=10) == 0
                assert termios.tcgetattr(slave) == original
                assert source.read_bytes() == b'YZ' + SOURCE
                assert other.read_bytes() == OTHER
                assert (root / '未読 file').read_bytes() == b'third file\n'
                assert added.read_bytes() == b'added text\n'
                return dict(source=source.read_bytes().decode(), other=other.read_bytes().decode())

            if case == 'batch-workflow':
                command('set hidden')
                insert_prefix(b'Z', 'Zone')
                clean = root / '未読 file'
                clean.write_bytes(b'keep me\n')
                command(r'badd 未読\ file')
                command('balt other')
                command('ls')
                await_screen(lambda s: any('"未読 file"' in line for line in s['lines'])
                             and any('#' in line and '"other"' in line for line in s['lines']))
                assert source.read_bytes() == SOURCE
                os.write(master, b'\r')
                await_screen(starts('Zone'))
                command('buffer #')
                await_screen(starts('four'))
                insert_prefix(b'Y', 'Yfour')
                command('setlocal readonly')
                command('wqall')
                error = await_screen(lambda s: any('E45:' in line for line in s['lines']))
                assert child.poll() is None
                assert source.read_bytes() == b'Z' + SOURCE
                assert other.read_bytes() == OTHER
                if 'Press ENTER' in error['lines'][-1]:
                    os.write(master, b'\r')
                    await_screen(starts('Yfour'))

                command('wall!')
                await_screen(lambda _: other.read_bytes() == b'Y' + OTHER)
                assert child.poll() is None
                insert_prefix(b'X', 'XYfour')
                command('xall')
                assert child.wait(timeout=10) == 0
                assert termios.tcgetattr(slave) == original
                assert source.read_bytes() == b'Z' + SOURCE
                assert other.read_bytes() == b'XY' + OTHER
                assert clean.read_bytes() == b'keep me\n'
                return dict(source=source.read_bytes().decode(), other=other.read_bytes().decode())

            if case == 'startup-workflow':
                command('ls')
                await_screen(lambda state: any('"未読 file"' in line for line in state['lines'])
                             and any('"other"' in line for line in state['lines']))
                os.write(master, b'\r')
                await_screen(starts('one'))

                os.write(master, b'iZ')
                await_screen(starts('Zone'))
                os.write(master, b'\x1b')
                await_screen(lambda state: '-- INSERT --' not in state['lines'][-1])
                command('bnext')
                await_screen(lambda state: state['lines'][-1].startswith('E37:'))
                assert source.read_bytes() == SOURCE
                command('bnext!')
                await_screen(starts('four'))
                command('bmodified')
                await_screen(starts('Zone'))
                command('write')
                await_screen(lambda state: source.read_bytes() == b'Z' + SOURCE)
                command('blast')
                await_screen(starts('third file'))
                command('buffer 2')
                await_screen(starts('four'))
                command('q!')
                assert child.wait(timeout=10) == 0
                assert termios.tcgetattr(slave) == original
                assert source.read_bytes() == b'Z' + SOURCE
                assert other.read_bytes() == OTHER
                assert (root / '未読 file').read_bytes() == b'third file\n'
                return dict(source=source.read_bytes().decode(), other=other.read_bytes().decode())

            command('split other' if case == 'split' else 'edit other')
            await_screen(starts('four'))

            dirty = case in ('force', 'hidden', 'autowrite')
            if case in ('hidden', 'autowrite'):
                command('set ' + case)
            if dirty:
                stage = 'edit other'
                os.write(master, b'iZ')
                await_screen(starts('Zfour'))
                os.write(master, b'\x1b')
                deadline = time.monotonic() + 1.2
                while time.monotonic() < deadline:
                    receive()
            if case == 'force':
                command('buffer source')
                await_screen(lambda state: state['lines'][-1].startswith('E37:'))
                assert other.read_bytes() == OTHER

            expected_source = b'fresh\ntwo\nthree\n' if case == 'refresh' else SOURCE
            if case == 'refresh':
                source.write_bytes(expected_source)
            command(switch)
            selected = await_screen(starts('fresh' if case == 'refresh' else 'one'))
            if case == 'autowrite':
                assert other.read_bytes() == b'Z' + OTHER
            command('buffer #')
            returned = await_screen(starts('Zfour' if dirty else 'four'))

            if case == 'split':
                command('q')
                await_screen(starts('one'))
                command('q!')
            else:
                command('wq' if dirty else 'q!')
            assert child.wait(timeout=10) == 0
            assert termios.tcgetattr(slave) == original
            assert source.read_bytes() == expected_source
            assert other.read_bytes() == (b'Z' + OTHER if dirty else OTHER)
            return dict(selected=visible(selected), returned=visible(returned))
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)


def main():
    observations = []
    for case, switch in CASES:
        native = observe(case, switch, True)
        rust = observe(case, switch, False)
        differences = [key for key in native if native[key] != rust[key]]
        observations.append(dict(case=case, command=switch, native=native, rust=rust, differences=differences))
        OUTPUT.write_text(json.dumps(observations))
        print(case, differences, flush=True)
    assert not any(row['differences'] for row in observations)


if __name__ == '__main__':
    main()
