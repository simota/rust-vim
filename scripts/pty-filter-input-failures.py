#!/usr/bin/env python3
"""input write/fsync/closeの実失敗と診断・ACK・保存・端末復元をNative/Mainで照合する。"""
import fcntl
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
TEXT = b'abcdef\nnext\nlast\n'
FAULTS = ['write', 'partial', 'fsync', 'close', 'write+fsync', 'write+close', 'fsync+close', 'partial+fsync']
CASES = [(command + ('-ro|' if readonly else '-noro|') + fault, TEXT,
          b':set ro\r' if readonly else b':set noro\r', (':' + command + '\r').encode(), False)
         for command in ['%!cat', '1write !cat'] for readonly in [True, False] for fault in FAULTS]
assert len(CASES) == 32
CASES += [(command + ('-ro|' if readonly else '-noro|') + fault, TEXT,
           b':set ro\r' if readonly else b':set noro\r', (':' + command + '\r').encode(), False)
          for command in ['g/^a/1!cat', 'g/^a/1write !cat'] for readonly in [True, False]
          for fault in ['write', 'fsync', 'close']]
assert len(CASES) == 44
_shim_directory = tempfile.TemporaryDirectory(prefix='rv-filter-input-pty-shim-')
LIBRARY = Path(_shim_directory.name) / 'fault.so'
subprocess.run(['cc', '-shared', '-fPIC', '-Wall', '-Wextra', '-Werror',
                str(ROOT / 'crates/rust-vim/tests/support/filter_input_failure.c'),
                '-ldl', '-o', str(LIBRARY)], check=True)



def plain(raw):
    return re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw)


def observe(case, signal_byte, native, input_delay_us=0):
    label, original, prelude, command = case[:4]
    fault = label.rsplit('|', 1)[1]
    warning_expected = len(case) == 4 or case[4]
    answers = after = b''
    with tempfile.TemporaryDirectory(prefix='rv-w10-sub-pty-') as directory:
        source, saved = Path(directory) / 'source', Path(directory) / 'saved'
        source.write_bytes(original)
        other = Path(directory) / 'other'
        other.write_bytes(b'added\nline\n')
        command = command.replace(b'<other>', os.fsencode(other))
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
        if native:
            args += ['--cmd', "let g:tmp=tempname() | let $RV_TEST_NATIVE_FILTER_DIR=fnamemodify(g:tmp, ':h')"]
        process = subprocess.Popen(args + [str(source)], stdin=slave, stdout=slave,
                                   stderr=slave, preexec_fn=own_terminal,
                                   env={**os.environ, 'TERM': 'xterm-256color', 'LD_PRELOAD': str(LIBRARY),
                                        'RV_TEST_FILTER_INPUT_FAULT': fault, 'RV_TEST_FILTER_INPUT_DELAY_US': str(input_delay_us), 'RV_TEST_FILTER_INPUT_TRACE': str(Path(directory) / 'trace')})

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
                    'rows': [''.join(row).rstrip().replace(directory, '<root>') for row in full['grid']]}

        try:
            wait(lambda: original.split(b'\n')[0] in plain(raw) and not termios.tcgetattr(slave)[3] & termios.ISIG)
            os.write(master, prelude)
            pump(.2)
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
            if b'\x1b' in command and signal_byte != b'\x03':
                pump(1.1)
            if len(case) > 5 and case[5]:
                os.write(master, case[5])
                pump(1.1 if b'\x1b' in case[5] else .2)
            # 故障処理はworker/OSの完了を待つ。固定時間だけで途中画面を採取しない。
            wait(lambda: screen()['rows'][-1] == 'Press ENTER or type command to continue')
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
            row['calls'] = [dict(zip(['stage', 'action', 'pid', 'count', 'path'], line.split('\t', 4)))
                            for line in (Path(directory) / 'trace').read_text().splitlines()]
            steps = [('write', 'partial'), ('write', 'fail')] if 'partial' in fault else [('write', 'fail' if 'write' in fault else 'pass')]
            steps += [('fsync', 'fail' if 'fsync' in fault else 'pass'), ('close', 'fail' if 'close' in fault else 'pass')]
            assert [(call['stage'], call['action']) for call in row['calls']] == steps
            assert len({call['pid'] for call in row['calls']}) == 1
            diagnostic = 'E512: Close failed' if 'close' in fault else ('E667: Fsync failed' if 'fsync' in fault else 'E514: write error (file system full?)')
            assert diagnostic in post['rows'][-5]
            assert post['rows'][-4] == 'WARNING: Original file may be lost or damaged'
            assert post['rows'][-3] == "don't quit the editor until the file is successfully written!"
            assert post['rows'][-2].startswith("E482: Can't create file ")
            assert post['rows'][-1] == 'Press ENTER or type command to continue'
            if not native:
                assert not Path(row['calls'][0]['path']).parent.exists()
            return row
        except BaseException:
            (ROOT / 'target/filter-input-failures-pty-unexpected.json').write_text(json.dumps({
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

def normalized_rows(screen, during, calls):
    rows = [re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in screen['rows']]
    for call in calls:
        rows = [row.replace(call['path'], '<input>') for row in rows]
    # 既存の常設status行だけを、ACKに使われていないとき除く。
    if during or 'Press ENTER' not in rows[-1]:
        rows = rows[:22] + rows[23:]
    return rows


rows, failures = [], []
output = ROOT / 'target/filter-input-failures-pty.json'
for case in CASES:
    for signal_byte in (case[6] if len(case) > 6 else ([b'\x03'] if len(case) > 5 else ([b'', b'\x03', b'\x1c'] if len(case) == 4 or case[4] else [b'']))):
        try:
            native = observe(case, signal_byte, True)
            actual = observe(case, signal_byte, False)
        except AssertionError as error:
            unexpected = json.loads((ROOT / 'target/filter-input-failures-pty-unexpected.json').read_text())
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
            if normalized_rows(native[phase], phase == 'during', native['calls']) != normalized_rows(actual[phase], phase == 'during', actual['calls']):
                differences.append(phase + '.rows')
        rows.append({'native': native, 'rust': actual, 'differences': differences})
        if differences:
            failures.append({'label': case[0], 'signal': list(signal_byte), 'differences': differences})
        output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows, 'failures': failures}, ensure_ascii=False))
        print(case[0], list(signal_byte), differences, flush=True)
assert len(rows) == 44
assert not failures, failures
print('Filter input: 44 Main/Native PTY pairs matched', flush=True)


# 元44条件を保ち、書込み失敗の完了が遅いNative/Mainの観測も検証する。
delayed = {}
case = next(case for case in CASES if case[0] == 'g/^a/1!cat-noro|write')
for key, native in [('native', True), ('rust', False)]:
    delayed[key] = observe(case, b'', native, input_delay_us=400000)
    assert bytes(delayed[key]['saved']) == TEXT and bytes(delayed[key]['source']) == TEXT
for phase in ['post', 'acknowledged']:
    assert delayed['native'][phase]['cursor'] == delayed['rust'][phase]['cursor']
    assert normalized_rows(delayed['native'][phase], False, delayed['native']['calls']) == normalized_rows(delayed['rust'][phase], False, delayed['rust']['calls'])
(ROOT / 'target/filter-input-failures-delayed-pty.json').write_text(json.dumps(delayed))
print('Filter input: delayed Native/Main 2 observations matched', flush=True)
_shim_directory.cleanup()
