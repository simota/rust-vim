#!/usr/bin/env python3
"""filter入力の実I/O作成失敗をNative/Mainの画面・保存・端末復元へ照合する。"""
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
CASES = [(kind, TEXT, b':set ro\r', (':' + command + '\r').encode(), True) for kind, command in [
    ('read', 'read <other>'), ('read-zero', '0read <other>'),
    ('read-bar', 'read <other>|normal! x'), ('read-global', 'g/^a/read <other>'),
    ('read-shell', r"read !printf 'added\n'"), ('filter-all', r"%!printf 'added\n'"),
    ('filter-line', r"1!printf 'added\n'"), ('read-shell-zero', r"0read !printf 'added\n'"),
]]


def plain(raw):
    return re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw)


def observe(case, signal_byte, native):
    label, original, prelude, command = case[:4]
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
            row["denied"] = (Path(directory) / "denied").read_text().splitlines()
            return row
        except BaseException:
            (ROOT / 'target/filter-preparation-pty-unexpected.json').write_text(json.dumps({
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



CASES = [(label, TEXT, prelude, command, False) for label, prelude, command in [
 ('readonly-all', b':set ro\r', b':%!cat\r'), ('readonly-line', b':set ro\r', b':1!cat\r'),
 ('normal-all', b':set noro\r', b':%!cat\r'), ('normal-line', b':set noro\r', b':1!cat\r'),
]]
CASES += [(label, TEXT, prelude, command, False) for label, prelude, command in [
 ('readonly-global-all', b':set ro\r', b':g/^a/%!cat\r'),
 ('readonly-global-line', b':set ro\r', b':g/^a/1!cat\r'),
 ('normal-global-all', b':set noro\r', b':g/^a/%!cat\r'),
 ('normal-global-line', b':set noro\r', b':g/^a/1!cat\r'),
]]
from unittest import mock
real_popen = subprocess.Popen
VIM_PATH = Path(VIM).resolve()
def popen(args, *rest, **kwargs):
 if isinstance(args,(list,tuple)) and args:
  executable=Path(args[0]).resolve()
  if executable in [VIM_PATH,Path(BINARY).resolve()]:
   args=list(args);trace=Path(args[-1]).parent/'denied'
   if executable==VIM_PATH:
    args[1:1]=['--cmd', "let g:tmp=tempname() | let $RV_TEST_NATIVE_FILTER_DIR=fnamemodify(g:tmp, ':h')"]
   kwargs['env']={**kwargs.get('env',os.environ),'LD_PRELOAD':str(library),'RV_TEST_FILTER_DENY':'1','RV_TEST_FILTER_TRACE':str(trace)}
 return real_popen(args,*rest,**kwargs)
rows=[]
with tempfile.TemporaryDirectory(prefix='rv-preparation-pty-shim-') as build:
 library=Path(build)/'deny.so'
 subprocess.run(['cc','-shared','-fPIC','-Wall','-Wextra','-Werror',str(ROOT/'crates/rust-vim/tests/support/filter_preparation_deny.c'),'-ldl','-o',str(library)],check=True)
 with mock.patch.object(subprocess,'Popen',popen):
  for case in CASES:
   expected=observe(case,b'',True);actual=observe(case,b'',False)
   differences=[k for k in ['saved','source','exit','restored'] if expected[k]!=actual[k]]
   for phase in ['post','acknowledged']:
    if expected[phase]['cursor']!=actual[phase]['cursor']:differences.append(phase+'.cursor')
    def normalize(item):
     return [line.replace(item['denied'][0],'<input>') for line in normalized_rows(item[phase],False)]
    if normalize(expected)!=normalize(actual):differences.append(phase+'.rows')
   rows.append({'native':expected,'rust':actual,'differences':differences})
   (ROOT / 'target/filter-preparation-pty.json').write_text(json.dumps({'observations': rows, 'failures': [r for r in rows if r['differences']]}));print(case[0],differences,flush=True)
assert len(rows)==8
assert not any(r['differences'] for r in rows)

print("Filter preparation: 8 Main/Native injected error displays, saved bytes and terminal restoration matched",flush=True)
