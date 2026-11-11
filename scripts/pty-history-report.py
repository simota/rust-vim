#!/usr/bin/env python3
"""履歴情報/ACKの実待機・signal・画面・保存・端末復元をNative/Mainで照合する。"""
import fcntl
import ctypes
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

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
VERSION = subprocess.check_output([VIM, '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
BINARY = str(Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve())
SCREEN = str(ROOT / 'target/debug/examples/command-screen')
WARNING = 'W10: Warning: Changing a readonly file'
TEXT = b'abcdef\nnext\n'
PRELUDE = b'xxx:w\r:set ro\r'
CASES = [
    ('normal-u', TEXT, PRELUDE, b'u'),
    ('normal-count', TEXT, PRELUDE, b'9u'),
    ('normal-redo', TEXT, b'xxx3u:set ro\r', b'9\x12'),
    ('normal-earlier', TEXT, PRELUDE, b'9g-'),
    ('normal-later', TEXT, b'xxx3u:set ro\r', b'9g+'),
    ('ex-undo', TEXT, PRELUDE, b':undo\r'),
    ('ex-number', TEXT, PRELUDE, b':undo 0\r'),
    ('ex-file', TEXT, PRELUDE, b':earlier 1f\r'),
    ('ex-time', TEXT, PRELUDE, b':earlier 9s\r'),
    ('bar-edit', TEXT, PRELUDE, b':undo|normal! x\r'),
    ('bar-undo', TEXT, PRELUDE, b':undo|undo\r'),
    ('bar-normal', TEXT, PRELUDE, b':undo|normal! u\r'),
    ('global', TEXT, PRELUDE, b':g/./undo\r'),
    ('global-time', TEXT, PRELUDE, b':g/./earlier 9s\r'),
    ('lower-row', b''.join(f'abcdef{n}\n'.encode() for n in range(8)),
     b'3jxxx:w\r:set ro\r', b':undo\r'),
    ('ordinary-u', TEXT, b'xxx', b'u', False),
    ('ordinary-count', TEXT, b'xxx', b'9u', False),
    ('ordinary-redo', TEXT, b'xxx3u', b'9\x12', False),
    ('oldest', TEXT, b'', b'u', False),
    ('newest', TEXT, b'', b'\x12', False),
    ('empty-earlier', TEXT, b'', b'g-', False),
    ('reused-entry', TEXT, b':normal! xjxkx\r', b'u', False),
    ('one-deleted-line', TEXT, b'dd', b'u', False),
    ('two-deleted-lines', TEXT, b'2dd', b'u', False),
    ('dummy-row', TEXT, b'2ddo\x1b', b'u', False),
    ('ordinary-bar', TEXT, b'xxx', b':undo|undo\r', False),
    ('ordinary-normal', TEXT, b'xxx', b':normal! uu\r', False),
    ('ordinary-global', TEXT, b'xxx', b':g/./undo\r', False),
    ('global-zero-time', TEXT, PRELUDE, b':g/./earlier 0s\r', False),

]


def plain(raw):
    return re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw)


def observe(case, signal_byte, native):
    label, original, prelude, command = case[:4]
    warning_expected = len(case) == 4 or case[4]
    answers = after = b''
    with tempfile.TemporaryDirectory(prefix='rv-w10-sub-pty-') as directory:
        source, saved = Path(directory) / 'source', Path(directory) / 'saved'
        source.write_bytes(original)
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
        process = subprocess.Popen(args + [str(source)], stdin=slave, stdout=slave,
                                   stderr=slave, preexec_fn=own_terminal,
                                   env={**os.environ, 'TERM': 'xterm-256color'})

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
                    'rows': [''.join(row).rstrip() for row in full['grid']]}

        try:
            wait(lambda: original.split(b'\n')[0] in plain(raw) and not termios.tcgetattr(slave)[3] & termios.ISIG)
            os.write(master, prelude)
            pump(.2)
            prepared_source = original
            if b':w\r' in prelude:
                assert prelude in (PRELUDE, b'3jxxx:w\r:set ro\r')
                prepared_lines = original.splitlines(keepends=True)
                prepared_row = 3 if prelude.startswith(b'3j') else 0
                prepared_lines[prepared_row] = prepared_lines[prepared_row][3:]
                prepared_source = b''.join(prepared_lines)
            wait(lambda: source.read_bytes() == prepared_source)
            assert source.read_bytes() == prepared_source
            if b':w\r' in prelude:
                # rename後もdirectory syncと入力再開は未完了になり得る。
                wait(lambda: screen()['cursor'][1] < 22)
            original = source.read_bytes()
            offset = len(raw)
            start = time.monotonic()
            os.write(master, command)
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
            post = screen()
            # hit-enterだけに応答し、通常状態へ余計な移動キーを入れない。
            if 'Press ENTER' in post['rows'][-1]:
                os.write(master, b'\r')
                pump(.2)
            acknowledged = screen()
            os.write(master, (':wq! ++enc=utf-8 ' + str(saved) + '\r').encode())
            wait(lambda: process.poll() is not None)
            row = {'native': native, 'label': label, 'signal': list(signal_byte),
                   'during': during, 'post': post, 'acknowledged': acknowledged,
                   'seconds': resumed, 'saved': list(saved.read_bytes()),
                   'source': list(source.read_bytes()), 'exit': process.wait(),
                   'restored': termios.tcgetattr(slave) == before, 'raw': list(raw)}
            assert row['exit'] == 0 and row['restored'] and source.read_bytes() == original
            return row
        except BaseException:
            (ROOT / 'target/history-report-pty-unexpected.json').write_text(json.dumps({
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

def normalized_rows(screen, during):
    rows = [re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in screen['rows']]
    # 既存の常設status行だけを、ACKに使われていないとき除く。
    if during or 'Press ENTER' not in rows[-1]:
        rows = rows[:22] + rows[23:]
    return rows


rows, failures = [], []
output = ROOT / 'target/history-report-pty.json'
for case in CASES:
    for signal_byte in ([b'', b'\x03'] if len(case) == 4 or case[4] else [b'']):
        try:
            native = observe(case, signal_byte, True)
            actual = observe(case, signal_byte, False)
        except AssertionError as error:
            unexpected = json.loads((ROOT / 'target/history-report-pty-unexpected.json').read_text())
            rows.append({'unexpected': unexpected, 'error': str(error)})
            failures.append({'label': case[0], 'signal': list(signal_byte), 'differences': ['observation failed']})
            output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows, 'failures': failures}, ensure_ascii=False))
            print(case[0], list(signal_byte), 'observation failed', flush=True)
            continue
        differences = [key for key in ['saved', 'source', 'exit', 'restored'] if native[key] != actual[key]]
        for phase in ['during', 'post', 'acknowledged']:
            if phase == 'during' and native[phase] is None and actual[phase] is None:
                continue
            if native[phase]['cursor'] != actual[phase]['cursor']:
                differences.append(phase + '.cursor')
            if normalized_rows(native[phase], phase == 'during') != normalized_rows(actual[phase], phase == 'during'):
                differences.append(phase + '.rows')
        rows.append({'native': native, 'rust': actual, 'differences': differences})
        if differences:
            failures.append({'label': case[0], 'signal': list(signal_byte), 'differences': differences})
        output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows, 'failures': failures}, ensure_ascii=False))
        print(case[0], list(signal_byte), differences, flush=True)
assert len(rows) == 44
assert not failures, failures
print('History report: 44 Main/Native PTY pairs matched', flush=True)

# 前置saveを遅らせても、元のreadonly観測区間と全画面を保つ。
with tempfile.TemporaryDirectory(prefix='rv-history-prelude-shim-') as shim_directory:
    library = Path(shim_directory) / 'delay.so'
    subprocess.run(['cc', '-shared', '-fPIC', '-Wall', '-Wextra', '-Werror',
                    str(ROOT / 'crates/rust-vim/tests/support/history_save_delay.c'),
                    '-ldl', '-o', str(library)], check=True)
    # Nativeのtime()とRustのCLOCK_REALTIMEを同じ入力にし、単調時計は進める。
    clock = ctypes.CDLL(str(library))
    class Timespec(ctypes.Structure):
        _fields_ = [('seconds', ctypes.c_long), ('nanoseconds', ctypes.c_long)]
    clock.time.restype = ctypes.c_long
    epoch = ctypes.c_long()
    assert clock.time(ctypes.byref(epoch)) == epoch.value == 1800000000
    realtime = Timespec()
    assert clock.clock_gettime(time.CLOCK_REALTIME, ctypes.byref(realtime)) == 0
    assert (realtime.seconds, realtime.nanoseconds) == (1800000000, 0)
    monotonic = Timespec()
    assert clock.clock_gettime(time.CLOCK_MONOTONIC, ctypes.byref(monotonic)) == 0
    assert abs(monotonic.seconds + monotonic.nanoseconds / 1e9 - time.monotonic()) < 1
    controlled = {}
    controlled_output = ROOT / 'target/history-report-prelude-pty.json'
    environment_keys = ['LD_PRELOAD', 'RV_TEST_HISTORY_SAVE_DELAY_TRACE', 'RV_TEST_HISTORY_SAVE_DIRECTORY_DELAY']
    previous_environment = {key: os.environ.get(key) for key in environment_keys}
    case = next(case for case in CASES if case[0] == 'ex-number')
    try:
        os.environ['LD_PRELOAD'] = str(library)
        for name, native in [('native', True), ('rust', False)]:
            trace_path = Path(shim_directory) / (name + '.trace')
            os.environ['RV_TEST_HISTORY_SAVE_DELAY_TRACE'] = str(trace_path)
            controlled[name] = observe(case, b'\x03', native)
            controlled[name]['delay_trace'] = trace_path.read_text()
            controlled_output.write_text(json.dumps(controlled))
            stages = [line.split(maxsplit=3) for line in controlled[name]['delay_trace'].splitlines()]
            assert [row[0] for row in stages] == ['begin', 'end']
            assert stages[0][1] == stages[1][1]
            assert float(stages[1][2]) - float(stages[0][2]) >= .35
            assert bytes(controlled[name]['source']) == b'def\nnext\n'
        controlled['differences'] = [key for key in ['during', 'post', 'acknowledged', 'saved', 'source', 'exit', 'restored']
                                     if controlled['native'][key] != controlled['rust'][key]]
        controlled_output.write_text(json.dumps(controlled))
        assert not controlled['differences'], controlled['differences']
        print('History report prelude: 2 delayed saves, full screens and terminal restorations matched', flush=True)
        os.environ['RV_TEST_HISTORY_SAVE_DIRECTORY_DELAY'] = '1'
        directory_controls = []
        directory_output = ROOT / 'target/history-report-directory-pty.json'
        for label, signal_byte in [('ex-number', b'\x03'), ('global-zero-time', b'')]:
            case = next(case for case in CASES if case[0] == label)
            pair = {}
            for name, native in [('native', True), ('rust', False)]:
                trace_path = Path(shim_directory) / (label + '-' + name + '.trace')
                os.environ['RV_TEST_HISTORY_SAVE_DELAY_TRACE'] = str(trace_path)
                pair[name] = observe(case, signal_byte, native)
                pair[name]['delay_trace'] = trace_path.read_text() if trace_path.exists() else ''
                directory_output.write_text(json.dumps(directory_controls + [pair]))
                if not native:
                    stages = [line.split(maxsplit=3) for line in pair[name]['delay_trace'].splitlines()]
                    assert [row[0] for row in stages] == ['begin', 'end']
                    assert stages[0][1] == stages[1][1]
                    assert float(stages[1][2]) - float(stages[0][2]) >= .65
                assert bytes(pair[name]['source']) == b'def\nnext\n'
            pair['differences'] = [key for key in ['during', 'post', 'acknowledged', 'saved', 'source', 'exit', 'restored']
                                   if pair['native'][key] != pair['rust'][key]]
            directory_controls.append(pair)
            directory_output.write_text(json.dumps(directory_controls))
            assert not pair['differences'], pair['differences']
        assert len(directory_controls) == 2
        print('History report directory: 4 saves, full screens and terminal restorations matched', flush=True)
    finally:
        for key, value in previous_environment.items():
            if value is None:
                os.environ.pop(key, None)
            else:
                os.environ[key] = value
