#!/usr/bin/env python3
"""変換検査中のCtrl-Cと実I/O・画面・保存をNativeへ照合する。"""
import fcntl
import hashlib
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
SMALL = b'abcdef\nnext\nlast\n'
LARGE = b'abcdef\n' * 20000
KEYS = [b'\x03', b'\x1b[27;5;99~', b'\x1b[27;5;67~', b'\x1b[99;5u', b'\x1b[67;5u']
# 先行redの4対は先頭のまま保つ。
CASES = [(label, data, ro, '%!', b'\x03', stops, False)
         for label, data, stops in [('small', SMALL, False), ('large', LARGE, True)]
         for ro in [True, False]]
CASES += [('modified', LARGE, ro, '%!', key, True, False) for key in KEYS[1:] for ro in [True, False]]
CASES += [('write', LARGE, ro, 'write !', b'\x03', True, False) for ro in [True, False]]
CASES += [('global', LARGE, ro, 'g/^a/%!', b'\x03', True, False) for ro in [True, False]]
CASES += [('boundary-' + str(length), b'abcdef' + b'a' * (length - 6) + b'\n', False,
           '%!', b'\x03', stops, False) for length, stops in [(8191, True), (8192, False), (16383, True), (140000, False)]]
CASES += [('dos', b'abcdef\r\n' * 20000, ro, '%!', b'\x03', True, False) for ro in [True, False]]
CASES += [('control', LARGE, ro, '%!', b'', False, False) for ro in [True, False]]
CASES += [('read-marker', SMALL, ro, '%!', b'\x03', True, True) for ro in [True, False]]
CASES += [('japanese', ('abcdef日本語\n' * 10000).encode('iso2022_jp'), ro,
           '%!', b'\x03', True, False) for ro in [True, False]]
CASES += [('late-unrepresentable', LARGE, ro, '%!', b'\x03', True, False) for ro in [True, False]]
assert len(CASES) == 30
CASES += [('global-late-unrepresentable', LARGE, ro, 'g/^a/%!', b'\x03', True, False) for ro in [True, False]]
CASES += [('eof-view', LARGE + b'END_A\nEND_B\nEND_C\n', ro, '%!', key, bool(key), False) for key in [b'\x03', b''] for ro in [True, False]]
assert len(CASES) == 36
_shim = tempfile.TemporaryDirectory(prefix='rv-conversion-interrupt-shim-')
libraries = []
for name in ['filter_conversion_slow', 'filter_input_trace', 'filter_input_failure']:
    library = Path(_shim.name) / (name + '.so')
    subprocess.run(['cc', '-shared', '-fPIC', '-Wall', '-Wextra', '-Werror',
                    str(ROOT / 'crates/rust-vim/tests/support' / (name + '.c')),
                    '-ldl', '-o', str(library)], check=True)
    libraries.append(str(library))
LIBRARY = ':'.join(libraries)


def plain(raw):
    return re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw)


def acknowledgement_ready(screen, interrupted=False):
    prompt = 'Press ENTER or type command to continue'
    if interrupted:
        prompt = 'Interrupt: ' + prompt
    return (screen['rows'][-1] == prompt
            and screen['cursor'] == [len(prompt), len(screen['rows']) - 1])


def observe(case, native):
    label, original, readonly, command, interrupt, stops, marker = case
    with tempfile.TemporaryDirectory(prefix='rv-preparation-interrupt-') as directory:
        root = Path(directory)
        source, saved, child, trace, copy = [root / name for name in ['source', 'saved', 'child', 'trace', 'copy']]
        source.write_bytes(original)
        marker_data = (b'marker\n' * 20000).removesuffix(b'\n')
        (root / 'marker').write_bytes(marker_data)
        expected = marker_data + b'\n' + original if marker else original
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        raw = bytearray()

        def own_terminal():
            resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        args = [VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '--cmd',
                "let g:tmp=tempname() | let $RV_TEST_NATIVE_FILTER_DIR=fnamemodify(g:tmp, ':h') | let $RV_TEST_NATIVE_FILTER_PID=getpid() | set fencs=utf-8,cp932,euc-jp,latin1"] if native else [BINARY, '-u', 'NONE']
        process = subprocess.Popen(args + [str(source)], stdin=slave, stdout=slave, stderr=slave,
                                   preexec_fn=own_terminal, env={**os.environ, 'TERM': 'xterm-256color',
                                   'LD_PRELOAD': str(LIBRARY), 'RV_TEST_INPUT_SLOW': '1',
                                   'RV_TEST_INPUT_SLOW_TRACE': str(trace), 'RV_TEST_CONVERSION_ARM': str(root / 'arm'), 'RV_TEST_FILTER_WRITE_TRACE': str(root / 'writes'), 'RV_TEST_FILTER_INPUT_FAULT': 'observe', 'RV_TEST_FILTER_INPUT_TRACE': str(root / 'io')})

        def pump(duration):
            end = time.monotonic() + duration
            while time.monotonic() < end:
                if select.select([master], [], [], min(.01, max(0, end - time.monotonic())))[0]:
                    raw.extend(os.read(master, 65536))

        def wait(predicate):
            end = time.monotonic() + 10
            while not predicate():
                if process.poll() is not None:
                    assert predicate(), (label, native, process.returncode, bytes(raw[-1500:]))
                    return
                assert time.monotonic() < end, (label, native, bytes(raw[-1500:]))
                pump(.02)

        def screen():
            full = json.loads(subprocess.check_output([SCREEN, '--full'], input=bytes(raw), timeout=10))
            return {'cursor': full['cursor'],
                    'rows': [''.join(row).rstrip().replace(directory, '<root>') for row in full['grid']]}

        try:
            wait(lambda: original.removeprefix(b'\xef\xbb\xbf')[:6] in plain(raw) and not termios.tcgetattr(slave)[3] & termios.ISIG)
            os.write(master, (':edit! ++enc=iso-2022-jp ' + str(source) + '\r').encode())
            pump(.3)
            if label in ['late-unrepresentable', 'global-late-unrepresentable']:
                os.write(master, 'Go😀\x1b'.encode())
                pump(.2)
                expected = original + '😀\n'.encode()
            elif label == 'eof-view':
                os.write(master, b'G')
                pump(.2)
            if marker:
                os.write(master, (':0read ' + str(root / 'marker') + '\r').encode())
                pump(.4)
                os.write(master, b':set bin\r')
                pump(.15)
            os.write(master, b':set ro\r' if readonly else b':set noro\r')
            pump(.15)
            (root / 'arm').write_text('armed')
            offset = len(raw)
            script = command + 'cat' + (' >/dev/null' if command == 'write !' else '') + '; touch ' + str(child)
            os.write(master, (':' + script + '\r').encode())
            wait(lambda: trace.exists() and trace.read_text().startswith('entered\t') and trace.read_text().endswith('\n'))
            # The trace marks CPU entry, while painted bytes may still be
            # queued in the PTY. Drain them within the injected 1.2s pause.
            pump(.05)
            during_isig = bool(termios.tcgetattr(slave)[3] & termios.ISIG)
            during = screen()
            if interrupt:
                os.write(master, interrupt)
            def completed():
                current = screen()
                if stops:
                    return acknowledgement_ready(current, interrupted=True)
                if not child.exists():
                    return False
                if readonly and command != 'write !':
                    return acknowledgement_ready(current)
                return (current['cursor'] == [0, 0]
                        and current['rows'][0].startswith(original[:6].decode()))

            wait(completed)
            post = screen()
            child_started = child.exists()
            if 'Press ENTER' in post['rows'][-1]:
                os.write(master, b'\r')
                pump(.2)
            acknowledged = screen()
            if marker:
                os.write(master, (':20000write! ++bin ' + str(copy) + '\r').encode())
                wait(copy.exists)
                pump(.15)
            save_encoding = ' ++enc=utf-8' if label in ['late-unrepresentable', 'global-late-unrepresentable'] else ''
            os.write(master, (':wq!' + save_encoding + ' ' + str(saved) + '\r').encode())
            wait(lambda: process.poll() is not None)
            saved_bytes = saved.read_bytes()
            source_bytes = source.read_bytes()
            result = {'label': label, 'native': native, 'readonly': readonly, 'interrupt': list(interrupt),
                      'command': command, 'input_path': trace.read_text().split('\t', 1)[1].strip(),
                      'during_isig': during_isig, 'during': during, 'post': post, 'acknowledged': acknowledged,
                      'child_started': child_started, 'warning_visible': b'W10: Warning:' in plain(raw[offset:]),
                      'saved_len': len(saved_bytes), 'saved_sha256': hashlib.sha256(saved_bytes).hexdigest(),
                      'source_len': len(source_bytes), 'source_sha256': hashlib.sha256(source_bytes).hexdigest(),
                      'marker_copy': list(copy.read_bytes()) if marker else None,
                      'writes': (root / 'writes').read_text() if (root / 'writes').exists() else '',
                      'io': (root / 'io').read_text() if (root / 'io').exists() else '', 'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before, 'raw': list(raw)}
            (ROOT / 'target/conversion-interrupt-last.json').write_text(json.dumps(result))
            assert saved_bytes == expected and source_bytes == original, (label, native, 'saved/source bytes')
            assert result['exit'] == 0 and result['restored'] and not during_isig
            assert child_started == (not stops), (label, native, 'child')
            assert result['warning_visible'] == (readonly and not stops and command != 'write !')
            if marker:
                assert copy.read_bytes() == b'marker', (label, native, 'no-EOL marker')

            return result
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


def normalized(state, phase):
    lines = [line.replace(state['input_path'], '<input>') for line in state[phase]['rows']]
    return lines if 'Press ENTER' in lines[-1] else lines[:22] + lines[23:]


rows = []
output = ROOT / 'target/conversion-interrupt-pty.json'
for number, case in enumerate(CASES):
    native = observe(case, True)
    actual = observe(case, False)
    for state in [native, actual]:
        state['write_lengths'] = [int(line.split('\t')[0]) for line in state['writes'].splitlines()]
        paths = [line.split('\t', 1)[1] for line in state['writes'].splitlines()]
        paths += [match.group(1) for row in state['post']['rows'] if (match := re.match(r'^"([^"]+)" Interrupted$', row))]
        assert paths, state['post']
        state['input_path'] = paths[0]
        state['io_stages'] = [(fields[0], fields[1], int(fields[3]))
                              for line in state['io'].splitlines()
                              if (fields := line.split('\t'))[-1] == paths[0]]
        if case[5]:
            assert not state['write_lengths'] and not state['io_stages'], (number, state['native'], state['io_stages'])
        if not state['native']:
            assert not Path(state['input_path']).parent.exists()
    differences = [key for key in ['write_lengths', 'io_stages', 'child_started', 'warning_visible', 'during_isig', 'saved_len', 'saved_sha256',
                                   'source_len', 'source_sha256', 'marker_copy', 'exit', 'restored'] if native[key] != actual[key]]
    for phase in ['during', 'post', 'acknowledged']:
        if native[phase]['cursor'] != actual[phase]['cursor']:
            differences.append(phase + '.cursor')
        if normalized(native, phase) != normalized(actual, phase):
            differences.append(phase + '.rows')
    rows.append({'number': number, 'native': native, 'rust': actual, 'differences': differences})
    output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows}))
    print(number, case[0], case[2], differences, flush=True)
assert len(rows) == 36
assert not any(row['differences'] for row in rows), [(row['number'], row['differences']) for row in rows if row['differences']]
print('Conversion interrupt: 36 Main/Native I/O and PTY pairs matched', flush=True)
_shim.cleanup()
