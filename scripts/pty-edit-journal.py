#!/usr/bin/env python3
"""編集ジャーナルの追記と、保存・正常終了・強制終了時の状態を確かめる。"""
from contextlib import contextmanager
import errno
import fcntl
import os
from pathlib import Path
import pty
import re
import select
import signal
import struct
import subprocess
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve()
MAGIC = b'RVEDJR01'
SOURCE = b'alpha\nbeta\n'


def read_frames(path):
    data = path.read_bytes()
    if not data.startswith(MAGIC):
        return []
    frames = []
    offset = len(MAGIC)
    while offset + 16 <= len(data):
        length, expected_hash = struct.unpack_from('<QQ', data, offset)
        offset += 16
        payload = data[offset:offset + length]
        if len(payload) < length:
            break
        checksum = 0xcbf29ce484222325
        for byte in payload:
            checksum = ((checksum ^ byte) * 0x100000001b3) & 0xffffffffffffffff
        assert checksum == expected_hash
        frames.append(payload)
        offset += length
    return frames


def without_attributes(output):
    """Screen bytes without SGR attribute codes; prompts and messages are colored."""
    return re.sub(rb'\x1b\[[0-9;:]*m', b'', bytes(output))


@contextmanager
def session():
    with tempfile.TemporaryDirectory(prefix='rv-edit-journal-') as directory:
        root = Path(directory)
        (root / 'source').write_bytes(SOURCE)
        with open_editor(root) as result:
            yield result


@contextmanager
def open_editor(root, config='NONE'):
    journal_root = root / f'rust-vim-journal-{os.geteuid()}'
    source = root / 'source'
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
    original = termios.tcgetattr(slave)
    child = subprocess.Popen(
        [BINARY, '-u', config, source],
        cwd=root, stdin=slave, stdout=slave, stderr=slave,
        env={**os.environ, 'TERM': 'xterm-256color', 'HOME': str(root), 'TMPDIR': str(root), 'LC_ALL': 'C.UTF-8'},
    )
    output = bytearray()

    def receive():
        if select.select([master], [], [], .05)[0]:
            try:
                output.extend(os.read(master, 65536))
            except OSError as error:
                if error.errno != errno.EIO or child.poll() is None:
                    raise

    def until(predicate):
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline and child.poll() is None:
            receive()
            try:
                result = predicate()
            except FileNotFoundError:
                continue
            if result:
                return result
        raise AssertionError(bytes(output[-4096:]))

    def send(keys):
        os.write(master, keys)

    def files():
        return sorted(journal_root.glob('edit-*'))

    def records(count):
        journals = files()
        if len(journals) != 1:
            return None
        frames = read_frames(journals[0])
        if len(frames) != count + 1:
            return None
        assert frames[0][16:] == os.fsencode(source)
        return journals[0], frames[1:]

    def quit_cleanly():
        send(b':q!\r')
        assert child.wait(timeout=10) == 0
        assert termios.tcgetattr(slave) == original
        assert not files()

    try:
        def initial_file_drawn():
            plain = without_attributes(output)
            first = b'alpha' if config == 'NONE' else b'injected'
            return first in plain and b'beta' in plain
        if config != 'NONE':
            until(lambda: b'Press ENTER' in without_attributes(output))
            send(b'\r')
        until(initial_file_drawn)
        yield child, source, send, until, files, records, quit_cleanly, output
    finally:
        if child.poll() is None:
            child.kill()
            child.wait()
        os.close(master)
        os.close(slave)

def check_edit_and_undo_survive_kill():
    with session() as (child, source, send, until, _files, records, _quit, _output):
        send(b'iX\x1b')
        journal, first = until(lambda: records(1))
        send(b'u')
        _, edits = until(lambda: records(2))
        assert edits[0] == first[0]
        initial, updated = struct.unpack_from('<QQ', edits[0])
        undo_before, undo_after = struct.unpack_from('<QQ', edits[1])
        assert (updated, undo_before, undo_after) == (initial + 1, initial + 1, initial + 2)
        child.kill()
        assert child.wait(timeout=10) == -signal.SIGKILL
        assert read_frames(journal)[1:] == edits
        assert source.read_bytes() == SOURCE
        print('edit and undo remain after SIGKILL')


def check_save_resets_journal():
    with session() as (_child, source, send, until, files, records, quit_cleanly, _output):
        send(b'iX\x1b')
        old, edits = until(lambda: records(1))
        send(b':w\r')
        until(lambda: not files() and source.read_bytes() == b'X' + SOURCE)
        send(b'iY\x1b')
        journal, later = until(lambda: records(1))
        assert journal != old
        assert struct.unpack_from('<Q', later[0])[0] == struct.unpack_from('<QQ', edits[0])[1]
        quit_cleanly()
        assert source.read_bytes() == b'X' + SOURCE
        print('full save starts a new journal and clean quit removes it')


def check_restart_offers_recovery():
    with tempfile.TemporaryDirectory(prefix='rv-edit-recovery-') as directory:
        root = Path(directory)
        (root / 'source').write_bytes(SOURCE)
        with open_editor(root) as (child, source, send, until, _files, records, _quit, _output):
            send(b'iX\x1b')
            original, _ = until(lambda: records(1))
            child.kill()
            assert child.wait(timeout=10) == -signal.SIGKILL
            assert source.read_bytes() == SOURCE

        with open_editor(root) as (child, source, send, until, files, _records, _quit, output):
            until(lambda: '未保存の編集記録があります'.encode() in without_attributes(output))
            send(b':q\r')
            assert child.wait(timeout=10) == 0
            assert files() == [original]
            assert source.read_bytes() == SOURCE

        with open_editor(root) as (child, source, send, until, files, _records, _quit, output):
            def visible(text):
                return text.encode() in without_attributes(output)
            until(lambda: visible('未保存の編集記録があります'))
            assert source.read_bytes() == SOURCE
            send(b':recover\r')
            until(lambda: visible('を復元しました'))
            until(lambda: len(files()) == 1 and files()[0] != original)
            assert source.read_bytes() == SOURCE
            send(b':wq\r')
            assert child.wait(timeout=10) == 0
            assert source.read_bytes() == b'X' + SOURCE
            assert not files()
            print('restart offers recovery and the explicit write saves the replayed bytes')


def check_startup_read_and_interactive_edit_survive_restart():
    for reopen_with_config in (False, True):
        with tempfile.TemporaryDirectory(prefix='rv-journal-startup-') as directory:
            root = Path(directory)
            source = root / 'source'
            source.write_bytes(SOURCE)
            (root / 'other').write_bytes(b'injected\n')
            config = root / 'init.vim'
            config.write_bytes(b'read other\n')
            with open_editor(root, config) as (child, _, send, until, _, records, _, _):
                send(b'iX\x1b')
                journal, _ = until(lambda: records(2))
                child.kill()
                assert child.wait(timeout=10) == -signal.SIGKILL
                assert journal.exists()
                assert source.read_bytes() == SOURCE

            with open_editor(root, config if reopen_with_config else 'NONE') as (
                child, _, send, until, files, _, _, output
            ):
                def visible(text):
                    return text.encode() in without_attributes(output)
                until(lambda: visible('未保存の編集記録があります'))
                send(b':recover\r')
                until(lambda: visible('を復元しました'))
                until(lambda: len(files()) == 1 and files()[0] != journal)
                assert source.read_bytes() == SOURCE
                send(b':wq\r')
                assert child.wait(timeout=10) == 0
                assert source.read_bytes() == b'alpha\nXinjected\nbeta\n'
                assert not files()
                print(f'startup read and interactive edit recovered (config={reopen_with_config})')


check_edit_and_undo_survive_kill()
check_save_resets_journal()
check_restart_offers_recovery()
check_startup_read_and_interactive_edit_survive_restart()
