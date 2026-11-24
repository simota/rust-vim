#!/usr/bin/env python3
"""ファイル操作のEx区切り、名前の引用、後続コマンドを固定Vimと比較する。"""
import fcntl
import itertools
import json
import os
from pathlib import Path
import pty
import re
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time

from pty_wait import wait_for_exit

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
DRIVER = Path(os.environ.get('RV_EX_DRIVER', ROOT / 'target/debug/examples/ex-driver')).resolve()
BINARY = Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve()
OUTPUT = Path(os.environ.get('RV_FILE_SEPARATOR_OBSERVATIONS', ROOT / 'target/file-separators.json'))
ENV = {**os.environ, 'TERM': 'xterm-256color', 'RV_TEST_FILE_SEPARATOR_NAME': 'target'}
INITIAL = b'one\ntwo\n'
OTHER = b'changed\nline\n'
NATIVE = r'''
set nofixeol nobackup nowritebackup
call cursor(1, 1)
let failure = ''
try
  execute join(readfile('command', 'b'), "\n")
catch
  let failure = v:exception
endtry
let state = {'text': getline(1, '$'), 'name': expand('%'), 'cursor': getpos('.')[1:2],
      \ 'nu': &l:number, 'options': [&l:fileformat, &l:binary],
      \ 'error': matchstr(failure, 'E[0-9]\+:')}
call writefile([json_encode(state)], 'state')
qa!
'''


def files(root, exclude=()):
    return {os.fsencode(path.name).hex(): list(path.read_bytes())
            for path in root.iterdir() if path.name not in exclude}


def prepare(root):
    root.mkdir()
    (root / 'source').write_bytes(INITIAL)
    for stem in ('other', 'target'):
        (root / stem).write_bytes(OTHER)
        for quote, separator in itertools.product(('', '\\', '\\\\', '\x16', '\x16\\'), ('|', '\n', '"')):
            (root / (stem + quote + separator + 'tail')).write_bytes(OTHER)


def compare_case(root, command):
    native_root = root / 'native'
    rust_root = root / 'rust'
    prepare(native_root)
    prepare(rust_root)
    (native_root / 'command').write_bytes(command)
    (native_root / 'native.vim').write_text(NATIVE)
    subprocess.run([VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '--not-a-term',
                    'source', '-S', 'native.vim'], cwd=native_root, env=ENV, timeout=10,
                   check=True, capture_output=True)
    native = json.loads((native_root / 'state').read_bytes())
    native['files'] = files(native_root, ('native.vim', 'command', 'state'))
    (rust_root / 'program').write_text(json.dumps({
        'commands': [], 'byte_commands': [list(command)], 'observe_register_bytes': True,
        'observed_options': ['nu', 'fileformat', 'binary'],
    }))
    result = json.loads(subprocess.check_output(
        [str(DRIVER), 'source', 'program', '--commands'], cwd=rust_root, env=ENV, timeout=10))
    output = bytes(result['byte_command_output'][0])
    errors = re.findall(rb'^E[0-9]+:', output, re.M)
    rust = {
        'text': result['text'].split('\n'),
        'name': bytes(result['register_bytes']['%'][0]).decode(),
        'cursor': result['cursor'],
        'nu': result['options']['nu']['local'],
        'options': [result['options'][option]['local'] for option in ('fileformat', 'binary')],
        'error': (errors[-1] if errors else b'').decode(),
        'files': files(rust_root, ('program',)),
    }
    return {'command': list(command), 'native': native, 'rust': rust, 'output': list(output),
            'differences': [key for key in native if native[key] != rust[key]]}


def observe_exit(root, argv, keys):
    root.mkdir()
    (root / 'source').write_bytes(INITIAL)
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
    original = termios.tcgetattr(slave)
    output = bytearray()
    process = subprocess.Popen(argv + ['source'], cwd=root, env=ENV, stdin=slave,
                               stdout=slave, stderr=slave)
    try:
        deadline = time.monotonic() + 5
        while b'one' not in re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', output) or termios.tcgetattr(slave) == original:
            assert process.poll() is None and time.monotonic() < deadline, bytes(output[-1500:])
            if select.select([master], [], [], .05)[0]:
                output.extend(os.read(master, 65536))
        os.write(master, keys)
        code = wait_for_exit(process, master, output)
        return {'exit': code, 'restored': termios.tcgetattr(slave) == original,
                'files': files(root), 'output': list(output)}
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        os.close(master)
        os.close(slave)


def main():
    version = subprocess.check_output([VIM, '--version'], text=True)
    assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Included patches: 1-3995\n' in version
    commands = (b'e other', b'r other', b'w! target', b'e ++ff=unix +1 other', b'w! >>target')
    quotes = (b'', b'\\', b'\\\\', b'\\\\\\', b'\x16')
    endings = (b'\nset nu', b'\ntail|set nu', b'|set nu', b'|tail|set nu', b'" comment | set nu')
    cases = [base + quote + end for base, quote, end in itertools.product(commands, quotes, endings)]
    cases.extend(base + b'\\' for base in commands)
    assert len(cases) == 130
    cases.extend(b'w! $RV_TEST_FILE_SEPARATOR_NAME' + ending for ending in [
        b'\nset nu', b'\\\ntail|set nu', b'\\\\|tail|set nu',
    ])
    cases.extend((b'e +1\nother\nset nu', b'e +\nset nu'))
    terminal_cases = [
        ('wq-newline', b'A!\x1b:wq! target\x16\nw! unexpected\r', b'target'),
        ('wq-escaped-newline', b'A!\x1b:wq! target\\\x16\ntail\r', b'target\ntail'),
        ('wq-quoted-bar', b'A!\x1b:wq! target\x16\x16|tail\r', b'target\x16|tail'),
        ('quit-newline', b'A!\x1b:q!\x16\nw! unexpected\r', None),
    ]
    tests, terminal = [], []
    with tempfile.TemporaryDirectory(prefix='rv-file-ex-separators-') as directory:
        root = Path(directory)
        for index, command in enumerate(cases):
            case = root / str(index)
            case.mkdir()
            tests.append(compare_case(case, command))
        for label, keys, destination in terminal_cases:
            invocation = [VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE']
            native = observe_exit(root / (label + '-vim'), invocation, keys)
            rust = observe_exit(root / (label + '-rust'), [str(BINARY), '-u', 'NONE', '-i', 'NONE'], keys)
            terminal.append({'label': label, 'keys': list(keys), 'native': native, 'rust': rust})
            expected = {b'source'.hex(): list(INITIAL)}
            if destination is not None:
                expected[destination.hex()] = list(b'one!\ntwo\n')
            for side in (native, rust):
                assert side['files'] == expected and side['exit'] == 0 and side['restored'], (label, side)
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(json.dumps({'version': version, 'states': tests, 'terminal': terminal}))
    failures = [row for row in tests if row['differences']]
    assert len(tests) == 135 and not failures, failures
    print(f'File separators: {len(tests)} states and {len(terminal)} terminal exit pairs matched Vim 8.2')


if __name__ == '__main__':
    main()
