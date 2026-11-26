#!/usr/bin/env python3
"""起動設定内の保存と診断をVimと実端末で比較する。"""
from contextlib import ExitStack
from dataclasses import dataclass
import errno
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import select
import shutil
import signal
import struct
import subprocess
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
VIM = os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')
BINARY = Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve()
SCREEN = ROOT / 'target/debug/examples/command-wrap-screen'
OUTPUT = Path(os.environ.get('RV_STARTUP_WRITE_OBSERVATIONS', ROOT / 'target/startup-write-pty.json'))
BODY = b'abc\nnext\nlast\nend\n'
EDITED = b'Z\nnext\nlast\nend\n'
INSERT = b'normal! iZ\n'
ORIGINAL_REPORT = '"~/src" 4L, 18B'
WRITE_REPORT = '"~/src" 4L, 16B written'
ACK = 'Press ENTER or type command to continue'


@dataclass(frozen=True)
class Case:
    name: str
    config: bytes
    source: bytes | None
    first: str
    footer: str
    original: bytes | None = BODY
    other: bytes | None = None
    quit: bool = False
    readonly: bool = False
    columns: int = 80
    existing_other: bytes | None = None
    cursor_column: int | None = None
    cursor_row: int = 0
    quit_report_row: int = 0
    acknowledge: bool = True
    preread_warning: bool = False
    interrupt_preread: bool = False
    printed: bytes | None = None
    printed_during_startup: bytes | None = None


CASES = [
    Case('unread', b'write\n', BODY, 'abc', ORIGINAL_REPORT),
    Case('unread-missing', b'write\n', None, '', '"~/src" [New]', original=None),
    Case('unread-other', b'write! other\n', BODY, 'abc', ORIGINAL_REPORT),
    Case('unread-wq', b'wq!\n', BODY, 'abc', ORIGINAL_REPORT),
    Case('unread-readonly', b'set readonly\nwrite\n', BODY, 'abc', ORIGINAL_REPORT),
    Case('append-unread', b'write >>\n', BODY, 'abc', ORIGINAL_REPORT),
    Case('append-unread-other', b'write! >> other\n', BODY, 'abc', ORIGINAL_REPORT),
    Case('implicit', INSERT + b'write\n', EDITED, 'Z', WRITE_REPORT),
    Case('forced', INSERT + b'write!\n', EDITED, 'Z', WRITE_REPORT),
    Case('current-name', INSERT + b'write %\n', EDITED, 'Z', WRITE_REPORT),
    Case('new-file', INSERT + b'write\n', b'Z\n', 'Z', '"~/src" [New] 1L, 2B written', original=None),
    Case('other', INSERT + b'write other\n', BODY, 'Z', '"other" [New] 4L, 16B written', other=EDITED),
    Case('append-current', INSERT + b'write >>\n', BODY + EDITED, 'Z', '"~/src" 4L, 16B appended'),
    Case('append-existing', INSERT + b'write >> other\n', BODY, 'Z', '"other" 4L, 16B appended',
         other=b'previous' + EDITED, existing_other=b'previous'),
    Case('readonly', INSERT + b'set readonly\nwrite\n', BODY, 'Z', ''),
    Case('partial', INSERT + b'1write\n', BODY, 'Z', ''),
    Case('partial-force', INSERT + b'1write!\n', b'Z\n', 'Z', '"~/src" 1L, 2B written'),
    Case('wq', INSERT + b'wq\n', EDITED, f'"~/src" {WRITE_REPORT}', '', quit=True),
    Case('wq-force', INSERT + b'wq!\n', EDITED, f'"~/src" {WRITE_REPORT}', '', quit=True),
    Case('missing-parent', INSERT + b'write missing/file\n', BODY, 'Z', ''),
    Case('force-missing-parent', INSERT + b'write! missing/file\n', BODY, 'Z', ''),
    Case('wq-missing-parent', INSERT + b'wq missing/file\n', BODY, 'Z', ''),
    Case('copy-exists', INSERT + b'write other\n', BODY, 'Z', '',
         other=b'old bytes\n', existing_other=b'old bytes\n'),
    Case('wq-copy-exists', INSERT + b'wq other\n', BODY, 'Z', '',
         other=b'old bytes\n', existing_other=b'old bytes\n'),
    Case('copy-directory', INSERT + b'write .\n', BODY, 'Z', ''),
    Case('wq-copy-directory', INSERT + b'wq .\n', BODY, 'Z', '', columns=55),
    Case('force-copy-directory', INSERT + b'write! .\n', BODY, 'Z', ''),
    Case('force-wq-copy-directory', INSERT + b'wq! .\n', BODY, 'Z', '', columns=55),
    *[
        Case(f'force-silent-{command.decode()}-directory-{width}',
             INSERT + b'silent ' + command + b'! .\n', BODY, 'Z', '', columns=width)
        for command in (b'write', b'wq')
        for width in (55, 80)
    ],
    Case('permission', INSERT, BODY, 'Z', '', readonly=True, columns=160),
    Case('permission-wrapped', INSERT, BODY, 'Z', '', readonly=True),
    Case('permission-write', INSERT + b'write\n', BODY, 'Z', '', readonly=True, columns=160),
    Case('permission-force', INSERT + b'write!\n', EDITED, 'Z', WRITE_REPORT, readonly=True, columns=160),
    Case('permission-substitute', b's/^/Z/\n', BODY, 'Z', '', readonly=True, columns=160),
    Case('permission-substitute-wrapped', b's/^/Z/\n', BODY, 'Z', '', readonly=True),
    Case('permission-substitute-write', b's/^/Z/\nwrite\n', BODY, 'Z', '', readonly=True, columns=160),
    Case('permission-substitute-split', br's/^/Z\rY/' + b'\n', BODY, 'Z', '', readonly=True, cursor_row=1),
    Case('permission-substitute-twice', b's/^/Z/\ns/^/Y/\n', BODY, 'YZ', '', readonly=True),
    Case('permission-substitute-silent', b'silent s/^/Z/\n', BODY, 'Z', '', readonly=True, acknowledge=False),
    Case('permission-substitute-silent-bang', b'silent! s/^/Z/\n', BODY, 'Z', '', readonly=True, acknowledge=False),
    Case('substitute-printed-p', b's/^/Z/p\n', BODY, 'Z', '', columns=160, printed=b'Z'),
    Case('substitute-printed-l', b's/^/Z/l\n', BODY, 'Z', '', readonly=True, columns=160, printed=b'Z$'),
    Case('substitute-printed-number', b's/^/Z/#\n', BODY, 'Z', '', columns=160, printed=b'  1 Z'),
    Case('substitute-printed-number-list', b's/^/Z/l#\n', BODY, 'Z', '', readonly=True,
         columns=160, printed=b'  1 Z$'),
    Case('substitute-printed-separate', b's/^/Z/\nprint\n', BODY, 'Z', '', readonly=True, columns=160, printed=b'Z'),
    Case('substitute-printed-bar', b's/^/Z/ | print\n', BODY, 'Z', '', readonly=True, columns=160, printed=b'Z'),
    Case('substitute-printed-range', b's/^/Z/ | 1,3print\n', BODY, 'Z', '', columns=160,
         cursor_row=2, printed=b'Znextlast'),
    Case('substitute-printed-silent-prefix', b'silent s/^/Z/ | print\n', BODY, 'Z', '', columns=160, printed=b'Z'),
    Case('substitute-printed-silent', b'silent s/^/Z/p\n', BODY, 'Z', '', columns=160,
         printed=b'', acknowledge=False),
    Case('substitute-printed-quit', b's/^/Z/p | q!\n', BODY, 'Z', '', quit=True, quit_report_row=23,
         columns=160, printed=b'Z'),
    *[
        Case(f'startup-print-buffer-{size}', b's/^/' + b'Z' * size + b'/p\n', BODY,
             'Z' * min(size, 160), '', columns=160,
             printed=b'Z' * (1 + (size - 1) % 1024),
             printed_during_startup=b'Z' * (((size - 1) // 1024) * 1024))
        for size in (1024, 1025, 4096, 4097, 8500)
    ],
    Case('startup-print-buffer-across-lines', b's/^/' + b'Z' * 1024 + b'/p | 2print\n', BODY,
         'Z' * 160, '', columns=160, cursor_row=7, printed=b'next', printed_during_startup=b'Z' * 1024),
    Case('startup-print-buffer-exact-screen-row', b's/^/' + b'Z' * 1025 + b'/p\n', BODY,
         'Z' * 128, '', columns=128, printed=b'Z', printed_during_startup=b'Z' * 1024),
    Case('startup-print-buffer-split-utf8', ('s/^/' + '界' * 342 + '/p\n').encode(), BODY,
         '界' * 80, '', columns=160, printed='界'.encode()[1:],
         printed_during_startup='界'.encode() * 341 + '界'.encode()[:1]),
    Case('startup-print-buffer-quit', b's/^/' + b'Z' * 1025 + b'/p | q!\n', BODY,
         'Z', '', columns=160, quit=True, quit_report_row=23, printed=b'Z'),
    Case('write-twice', INSERT + b'write\nwrite\n', EDITED, 'Z', WRITE_REPORT),
    Case('write-twice-on-line', INSERT + b'write | write\n', EDITED, 'Z', WRITE_REPORT),
    Case('write-normal-move-write', INSERT + b'write\nnormal! h\nwrite\n', EDITED, 'Z', WRITE_REPORT),
    Case('write-normal-edit-write', INSERT + b'write\nnormal! aX\nwrite\n', b'ZX\nnext\nlast\nend\n',
         'ZX', '"~/src" 4L, 17B written', cursor_column=1),
    Case('write-normal-set-write', INSERT + b'write\nnormal! h\nset report=2\nwrite\n', EDITED, 'Z', WRITE_REPORT),
    Case('write-normal-three-times', INSERT + b'write\nnormal! h\nwrite\nnormal! h\nwrite\n',
         EDITED, 'Z', WRITE_REPORT, columns=160),
    Case('write-normal-then-two', INSERT + b'write\nnormal! h\nwrite\nwrite\n',
         EDITED, 'Z', WRITE_REPORT, columns=160),
    Case('write-normal-wq', INSERT + b'write\nnormal! h\nwq\n', EDITED, f'"~/src" {WRITE_REPORT}', '', quit=True),
    Case('write-read-current', INSERT + b'write | read other\n', EDITED, 'Z', '',
         other=b'P\nQ\nR\nS\n', existing_other=b'P\nQ\nR\nS\n', cursor_row=1),
    Case('write-read-empty', INSERT + b'write | read other\n', EDITED, 'Z', '',
         other=b'', existing_other=b'', cursor_row=1),
    Case('write-read-before', INSERT + b'write | 0read other\n', EDITED, 'P', '',
         other=b'P\nQ\nR\nS\n', existing_other=b'P\nQ\nR\nS\n'),
    Case('write-read-eof', INSERT + b'write | $read other\n', EDITED, 'Z', '',
         other=b'P\nQ\nR\nS\n', existing_other=b'P\nQ\nR\nS\n', cursor_row=4),
    Case('write-read-next-line', INSERT + b'write\nread other\n', EDITED, 'Z', '',
         other=b'P\nQ\nR\nS\n', existing_other=b'P\nQ\nR\nS\n', cursor_row=1),
    Case('read-after-insert', INSERT + b'read other\n', BODY, 'Z', '',
         other=b'P\nQ\nR\nS\n', existing_other=b'P\nQ\nR\nS\n', cursor_row=1),
    Case('permission-read-40', b'0read other\n', BODY, 'P', '', readonly=True, columns=40,
         other=b'P\nQ\n', existing_other=b'P\nQ\n'),
    Case('permission-read-80', b'read other\n', BODY, 'abc', '', readonly=True,
         other=b'P\nQ\n', existing_other=b'P\nQ\n', cursor_row=1),
    Case('permission-read-160', b'read other\n', BODY, 'abc', '', readonly=True, columns=160,
         other=b'P\nQ\n', existing_other=b'P\nQ\n', cursor_row=1),
    Case('permission-read-write', b'read other\nwrite\n', BODY, 'abc', '', readonly=True, columns=160,
         other=b'P\nQ\n', existing_other=b'P\nQ\n', cursor_row=1),
    Case('permission-read-bar-write-80', b'read other | write\n', BODY, 'abc', '', readonly=True,
         other=b'P\nQ\n', existing_other=b'P\nQ\n', cursor_row=1),
    Case('permission-read-bar-write-160', b'read other | write\n', BODY, 'abc', '', readonly=True, columns=160,
         other=b'P\nQ\n', existing_other=b'P\nQ\n', cursor_row=1),
    Case('permission-read-silent', b'silent read other\n', BODY, 'abc', '', readonly=True, columns=40,
         other=b'P\nQ\n', existing_other=b'P\nQ\n', cursor_row=1, acknowledge=False),
    Case('permission-read-silent-bang', b'silent! read other\n', BODY, 'abc', '', readonly=True, columns=160,
         other=b'P\nQ\n', existing_other=b'P\nQ\n', cursor_row=1, acknowledge=False),
    Case('set-readonly-before-read-40', b'set readonly\nread other\n', BODY, 'abc', '',
         readonly=True, columns=40, other=b'P\nQ\n', existing_other=b'P\nQ\n', cursor_row=1,
         preread_warning=True),
    Case('set-readonly-before-read-80', b'set readonly\nread other\n', BODY, 'abc', '',
         columns=80, other=b'P\nQ\n', existing_other=b'P\nQ\n', cursor_row=1, preread_warning=True),
    Case('set-readonly-before-read-percent', b'set readonly\nread %\n', BODY, 'abc', '',
         readonly=True, columns=160, cursor_row=1, preread_warning=True),
    Case('set-readonly-before-read-omitted', b'set readonly\nread\n', BODY, 'abc', '',
         columns=160, cursor_row=1, preread_warning=True),
    Case('set-readonly-before-read-write', b'set readonly\nread other | write\n', BODY, 'abc', '',
         readonly=True, columns=160, other=b'P\nQ\n', existing_other=b'P\nQ\n', cursor_row=1,
         preread_warning=True),
    Case('set-readonly-before-read-empty', b'set readonly\nread other\n', BODY, 'abc',
         '"~/src" [readonly] 4L, 18B', readonly=True, columns=160,
         other=b'', existing_other=b'', preread_warning=True),
    Case('set-readonly-before-read-missing', b'set readonly\nread missing\n', BODY, 'abc',
         '"~/src" [readonly] 4L, 18B', readonly=True, columns=160, preread_warning=True),
    Case('set-readonly-before-read-interrupt', b'set readonly\nread other\nset number\n', BODY, 'abc',
         '"~/src" [readonly] 4L, 18B', readonly=True, columns=160,
         other=b'P\nQ\n', existing_other=b'P\nQ\n', preread_warning=True, interrupt_preread=True),
    Case('set-readonly-before-silent-read', b'set readonly\nsilent read other\n', BODY, 'abc', '',
         readonly=True, columns=160, other=b'P\nQ\n', existing_other=b'P\nQ\n', cursor_row=1,
         acknowledge=False),
    Case('read-current-percent', b'read %\n', BODY, 'abc', '', columns=160, cursor_row=1),
    Case('read-current-omitted', b'read\n', BODY, 'abc', '', columns=160, cursor_row=1),
    Case('read-current-configured', b'read ++enc=utf-8 %\n', BODY, 'abc', '', columns=160, cursor_row=1),
    Case('read-current-parent', b'read %:h/src\n', BODY, 'abc', '', columns=160, cursor_row=1),
    Case('permission-read-current-percent', b'read %\n', BODY, 'abc', '', readonly=True, cursor_row=1),
    Case('permission-read-current-omitted', b'read\n', BODY, 'abc', '', readonly=True, cursor_row=1),
    Case('read-current-explicit-relative', b'read src\n', BODY, 'abc', '', columns=160, cursor_row=1),
    Case('read-current-explicit-dot', b'read ./src\n', BODY, 'abc', '', columns=160, cursor_row=1),
    Case('permission-force-40', INSERT + b'write!\n', EDITED, 'Z', WRITE_REPORT,
         readonly=True, columns=40),
    Case('permission-force-80', INSERT + b'write!\n', EDITED, 'Z', WRITE_REPORT,
         readonly=True, columns=80),
    Case('permission-wq-40', INSERT + b'wq!\n', EDITED, f'"~/src" {WRITE_REPORT}', '',
         quit=True, readonly=True, columns=40, quit_report_row=2),
    Case('permission-wq-80', INSERT + b'wq!\n', EDITED, f'"~/src" {WRITE_REPORT}', '',
         quit=True, readonly=True, columns=80, quit_report_row=1),
    Case('permission-wq-160', INSERT + b'wq!\n', EDITED, f'"~/src" {WRITE_REPORT}', '',
         quit=True, readonly=True, columns=160),
    Case('quit', b'q!\n', BODY, '', '', quit=True),
    Case('write-bar-quit', INSERT + b'write | q!\n', EDITED, '', '', quit=True),
    Case('write-then-quit', INSERT + b'write\nq!\n', EDITED, '', '', quit=True),
]


def observe(case, native, root):
    with ExitStack() as cleanup:
        root.mkdir()
        cleanup.callback(shutil.rmtree, root)
        directory = str(root)
        src, other, config = root / 'src', root / 'other', root / 'init.vim'
        if case.original is not None:
            src.write_bytes(case.original)
            if case.readonly:
                src.chmod(0o444)
        if case.existing_other is not None:
            other.write_bytes(case.existing_other)
        config.write_bytes(case.config)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, case.columns, 0, 0))
        attributes = termios.tcgetattr(slave)
        raw = bytearray()

        def control_terminal():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        args = [VIM, '-Nu', str(config), '-N', '-n', '-i', 'NONE'] if native else [BINARY, '-u', config]
        process = subprocess.Popen(
            args + [src], cwd=root, stdin=slave, stdout=slave, stderr=slave,
            preexec_fn=control_terminal, env={**os.environ, 'HOME': directory,
                                              'TERM': 'xterm-256color', 'LC_ALL': 'C.UTF-8',
                                              'LANGUAGE': 'C'},
        )

        def pump(timeout):
            end = time.monotonic() + timeout
            while time.monotonic() < end:
                if not select.select([master], [], [], min(.01, max(0, end - time.monotonic())))[0]:
                    continue
                try:
                    chunk = os.read(master, 65536)
                except OSError as error:
                    if error.errno != errno.EIO:
                        raise
                    break
                if not chunk:
                    break
                raw.extend(chunk)

        def screen():
            data = json.loads(subprocess.check_output(
                [SCREEN], input=json.dumps([list(raw), [[0, 24, case.columns]]]).encode(), timeout=10,
            ))
            return {'cursor': data['cursor'],
                    'rows': [''.join(line).rstrip().replace(directory, '<root>') for line in data['grid']]}

        def await_screen(ready):
            deadline = time.monotonic() + 10
            while True:
                pump(.025)
                frame = screen()
                if ready(frame):
                    pump(.05)
                    return screen()
                assert process.poll() is None and time.monotonic() < deadline, (case.name, native, frame)

        try:
            if case.quit:
                deadline = time.monotonic() + 10
                while process.poll() is None:
                    assert time.monotonic() < deadline, (case.name, native, screen())
                    pump(.025)
                pump(.05)
                initial, acknowledged = screen(), None
                assert initial['rows'][case.quit_report_row] == case.first, (case.name, native, initial)
            else:
                def ready_body(frame):
                    return (
                        frame['rows'][0] == case.first and frame['rows'][-1] == case.footer
                        and frame['cursor'][1] == case.cursor_row
                        and (case.cursor_column is None or frame['cursor'][0] == case.cursor_column)
                    )
                if case.acknowledge:
                    if case.interrupt_preread:
                        deadline = time.monotonic() + 10
                        while b'W10: Warning: Changing a readonly file' not in raw:
                            assert process.poll() is None and time.monotonic() < deadline, (case.name, native)
                            pump(.02)
                        os.kill(process.pid, signal.SIGINT)
                    acknowledgement = f'Interrupt: {ACK}' if case.interrupt_preread else ACK
                    initial = await_screen(lambda frame: acknowledgement in frame['rows'])
                    if case.printed_during_startup is not None:
                        before_screen = bytes(raw).partition(b'\x1b[?1049h')[0]
                        if case.printed_during_startup:
                            before_prompt, prompt, _ = before_screen.partition(ACK.encode())
                            assert prompt, (case.name, native)
                            before_prompt = re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', before_prompt)
                            payload = before_prompt.rstrip(b'\r\n').rsplit(b'\r\n', 1)[-1]
                            assert payload == case.printed_during_startup, (case.name, native)
                        else:
                            assert b'Z' not in before_screen, (case.name, native)
                    if case.preread_warning:
                        header = b'Error detected while processing ' + os.fsencode(config) + b':'
                        warning = b'line    2:W10: Warning: Changing a readonly file'
                        output = re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw)
                        start = output.find(header)
                        assert start >= 0 and output.find(warning, start + len(header)) >= 0, (case.name, native)
                    os.write(master, b'\r')
                    acknowledged = await_screen(ready_body)
                else:
                    initial = await_screen(lambda frame: ACK in frame['rows'] or ready_body(frame))
                    assert ACK not in initial['rows'], (case.name, native, initial)
                    acknowledged = None
                os.write(master, b':q!\r')
                deadline = time.monotonic() + 10
                while process.poll() is None:
                    assert time.monotonic() < deadline, (case.name, native, screen())
                    pump(.025)
            source = src.read_bytes() if src.exists() else None
            copied = other.read_bytes() if other.exists() else None
            assert source == case.source and copied == case.other, (case.name, native, source, copied)
            assert process.wait() == 0 and termios.tcgetattr(slave) == attributes
            if case.printed is not None:
                pump(.05)
                output = bytes(raw).rpartition(b'\x1b[?1049l')[2]
                output = re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', output)
                if case.quit:
                    assert output.endswith(case.printed), (case.name, native, output[-100:])
                else:
                    assert output.lstrip(b'\r\n') == case.printed, (case.name, native, output[-100:])
            return {'initial': initial, 'acknowledged': acknowledged,
                    'source': list(source) if source is not None else None,
                    'other': list(copied) if copied is not None else None}
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


def stable_observation(observation, directory):
    # Mask the random part of the temporary path, even when split across rows.
    nonce = directory.name.removeprefix('rv-startup-write-')
    assert len(nonce) == 8

    def stable_frame(frame):
        if frame is None:
            return None
        rows = frame['rows']
        joined = ''.join(rows)
        for size in range(len(nonce), 0, -1):
            mask = '_' * size
            for prefix in ('/tmp/rv-startup-write-', '/tmp/r...artup-write-'):
                joined = joined.replace(prefix + nonce[:size], prefix + mask)
            joined = joined.replace(nonce[-size:] + '/fixture/', mask + '/fixture/')
        offset = 0
        stable = []
        for row in rows:
            stable.append(joined[offset:offset + len(row)])
            offset += len(row)
        return {'cursor': frame['cursor'], 'rows': stable}

    return {**observation, 'initial': stable_frame(observation['initial']),
            'acknowledged': stable_frame(observation['acknowledged'])}


assert subprocess.check_output([VIM, '--version']).startswith(b'VIM - Vi IMproved 8.2 ')
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('startup-write-native.json').read_text(encoding='utf-8'))
results = []
for case in CASES:
    with tempfile.TemporaryDirectory(prefix='rv-startup-write-', dir='/tmp') as directory:
        root = Path(directory) / 'fixture'
        native, rust = observe(case, True, root), observe(case, False, root)
    stable_native = stable_observation(native, root.parent)
    stable_rust = stable_observation(rust, root.parent)
    differences = [field for field in native if native[field] != rust[field]]
    results.append({'label': case.name, 'native': native, 'rust': rust, 'differences': differences})
    OUTPUT.write_text(json.dumps({'observations': results}))
    expected = fixed.pop(case.name)
    assert stable_native == expected, ('fixed startup write state', case.name, 'Vim', expected, stable_native)
    assert stable_rust == expected, ('fixed startup write state', case.name, 'rust-vim', expected, stable_rust)
    print(case.name, differences, flush=True)
assert len(results) == 109
assert not any(row['differences'] for row in results)
assert not fixed, ('unused fixed startup write cases', list(fixed))
print(f'Startup write: {len(results)} Main/Native PTY pairs matched', flush=True)
