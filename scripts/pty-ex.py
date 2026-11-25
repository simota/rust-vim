#!/usr/bin/env python3
"""実Ex入口の省略形・保存継続・filenameと失敗を、Vimと保存バイトで照合する。"""
import errno
import fcntl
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

binary = Path('target/debug/rust-vim').resolve()
reference = shutil.which('vim')
assert reference
assert subprocess.check_output([reference, '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
os.environ['RV_FILENAME_TEST'] = 'env-output'
os.environ['RV_OPTION_SHELL'] = '/bin/sh'
original = '日\n'.encode()
edited = 'X日\n'.encode()
fixtures = [
    ('/日/copy0 | write | quit', {'input': edited * 2}, False),
    ('?日?copy0 | write | quit', {'input': edited * 2}, False),
    ('/missing/delete | write | quit', {'input': original}, True),
    ('copy 0 | write | quit', {'input': edited * 2}, False),
    ('read transfer-source | 1move$ | write | quit', {'input': b'second\n' + edited, 'transfer-source': b'second\n'}, False),
    ('delete | write | quit', {'input': b''}, False),
    ('yank a | write | quit', {'input': edited}, False),
    ('set ic tm=250 | write | quit', {'input': edited}, False),
    ('set sh=$RV_OPTION_SHELL shcf=-c | write `printf option-env` | quit!', {'input': original, 'option-env': edited}, False),
    ('write | quit', {'input': edited}, False),
    ('wri | qui', {'input': edited}, False),
    ('wq', {'input': edited}, False),
    ('wq!', {'input': edited}, False),
    ("set sh= | write 'literal' | quit!", {'input': original, "'literal'": edited}, True),
    ("set sh= | wq! 'literal'", {'input': original, "'literal'": edited}, False),
    ("set sh= | read 'warn-source' | quit!", {'input': original, "'warn-source'": original}, True),
    ("set sh= | edit! 'warn-source' | write second | quit!", {'input': original, "'warn-source'": original, 'second': original}, False),
    (r'set sh= shcf=/bin/sh\ -c | write `printf empty-shell` | quit!', {'input': original}, True),
    (r'set sh=/bin/sh\ -e | write `false; printf bad` | quit!', {'input': original}, False),
    (r'set sh=/bin/sh\ -c shcf= | write `printf shell-args` | quit!', {'input': original, 'shell-args': edited}, False),
    ('set sxq=( | write `printf quoted` | quit!', {'input': original, 'quoted': edited}, False),
    (r'set sxq=\" | write `printf quoted` | quit!', {'input': original}, False),
    (r'set shq=\" | write `printf quoted` | quit!', {'input': original, 'quoted': edited}, False),
    ('set shcf=-ec | write `false; printf bad` | quit!', {'input': original}, False),
    ('set shcf=-c | write `false; printf bad` | quit!', {'input': original, 'bad': edited}, False),
    ("set sh=/bin/false | write 'shell-output' | quit!", {'input': original, "'shell-output'": edited}, False),
    ('set sh=/bin/false | write `true` | quit!', {'input': original}, False),
    ('set sh=/bin/sh | write `true` | quit!', {'input': original, '`true`': edited}, False),
    ('set sh=/bin/false | set sh& | write `true` | quit!', {'input': original, '`true`': edited}, False),
    (r'write output\|name | quit!', {'input': original, 'output|name': edited}, False),
    ('write output\\  | quit!', {'input': original, 'output ': edited}, False),
    (r'write \% | quit!', {'input': original, '%': edited}, False),
    ('write % | quit', {'input': edited}, False),
    ('write missing/file | quit!', {'input': original}, True),
    ('edit! | write | quit', {'input': original}, False),
    ('edit! | edit % | write | quit', {'input': original}, False),
    ('edit! | write output | quit!', {'input': original, 'output': original}, False),
    ('edit | quit!', {'input': original}, True),
    ('read % | write | quit', {'input': edited + original}, False),
    ('0read % | write | quit', {'input': original + edited}, False),
    ('w out* | q!', {'input': original, 'out*': edited}, False),
    ('w $RV_FILENAME_TEST | q!', {'input': original, 'env-output': edited}, False),
    ('set sh=/bin/bash | w {out,new} | q!', {'input': original}, True),
    (r'set sh=/bin/bash\ +B | w {out,new} | q!', {'input': original, '{out,new}': edited}, False),
    ('w %:. | q', {'input': edited}, False),
    ('w %:~.copy | q!', {'input': original, 'input.copy': edited}, False),
    ('w %:p | q', {'input': edited}, False),
    ('w %:p.copy | q!', {'input': original, 'input.copy': edited}, False),
    ('w %:p:h/%:p:t.copy | q!', {'input': original, 'input.copy': edited}, False),
    ('e! %:p | wq', {'input': original}, False),
    ('r %:p | w %:p | q', {'input': edited + original}, False),
    ('w %:h/output | q!', {'input': original, 'output': edited}, False),
    ('w %:t.copy | q!', {'input': original, 'input.copy': edited}, False),
    ('w %:r.copy | q!', {'input': original, 'input.copy': edited}, False),
    ('w %:e.copy | q!', {'input': original}, True),
    ('w %:t:h.copy | q!', {'input': original, 'input:h.copy': edited}, False),
    ('wq output', {'input': original, 'output': edited}, True),
    ('wq! output', {'input': original, 'output': edited}, False),
    ('read % | 1wq! %', {'input': edited}, False),
    ('read % | 2wq output', {'input': original, 'output': original}, True),
    ('read % | 2wq! output', {'input': original, 'output': original}, False),
    ('read % | 1w! % | quit', {'input': edited}, True),
    ('read % | 1w % | quit!', {'input': original}, True),
    ('read % | read % | wq', {'input': edited + original + original}, False),
    ('read **/nested | write | quit', {'input': edited + original, 'dir/nested': original}, False),
    ('edit! **/nested | write output | quit!', {'input': original, 'dir/nested': original, 'output': original}, False),
]


fixtures += [
    (r's/日/[&]/g | wq', {'input': 'X[日]\n'.encode()}, False),
    (r'%s/X/\r/g | wq', {'input': '\n日\n'.encode()}, False),
    (r's/日/X/ | s/X/Y/g | wq', {'input': b'YY\n'}, False),
    ('s/missing/x/ | wq', {'input': original}, True),
    ('s/日/Y/gi | s/Y/日/& | wq', {'input': edited}, False),
    ('s/日/Y/g BAD | wq', {'input': original}, True),
    ('s/日/Y/g | s/Y/Z/&g | wq', {'input': 'XZ\n'.encode()}, False),
    ('s/日/Y/e 0 | s | wq', {'input': 'XY\n'.encode()}, False),
    ('s/日/Y/gnc | wq', {'input': edited}, False),
    (r's/X/X\r/ | %s/\n/,/ | wq', {'input': 'X,日,\n'.encode()}, False),
    (r'%s/\n/&/g | wq', {'input': edited + b'\n'}, False),
    (r's/X/X\r/ | 1s/X\n日/Y/ | wq', {'input': b'Y\n'}, False),
    (r'%s/\n/X/n | wq', {'input': edited}, False),
    (r's/X/X\r/ | %s/\n//g' + '\r:wq', {'input': edited}, False),
    (r'%s/\n//g' + '\r:wq', {'input': edited}, False),
    (r's/X/X\r/ | %s/\n//g ' + '\r:wq', {'input': edited}, False),
    (r's/日/\LAbC日/ | wq', {'input': 'Xabc日\n'.encode()}, False),
    (r's/X/\u\LxY/ | wq', {'input': 'Xy日\n'.encode()}, False),
    (r's/日/\Ußıſ/ | wq', {'input': 'XßIS\n'.encode()}, False),
    (r's/日/\U\é/ | wq', {'input': 'XÃ\n'.encode()}, False),
    (r's/X/X\r/ | %s/\(X\n日\)/\L&/ | wq', {'input': 'x\n日\n'.encode()}, False),
]


# Quit uses window addresses and a positive count, rather than buffer line ranges.
# These cases also verify that a rejected/forced quit never executes a write tail.
quit_fixtures = [
    (command, {'input': original}, False)
    for command in ['0q!', '1quit!', '.q!', '$q!', '-q!', '0,1q!', '1;1q!',
                    'q! 1', 'quit! 2', 'q! 01', 'q! 18446744073709551616',
                    '0q! 2', 'quit! | write', 'normal! u\r:q']
]
quit_fixtures += [
    (command, {'input': original}, True)
    for command in ['quit', 'q | write', 'qui | write', '2q!', '100q!', '+q!',
                    '%q!', "'aq!", '/日/q!', 'q! 0', 'q! 00', 'q! 1x',
                    'q! 1 2', 'quit! ignored', '2q! 1', '1q', 'q 2']
]
fixtures += quit_fixtures


def run(command, expected, failure, native, relative=False, initial=None, ready=None, after=None):
    with tempfile.TemporaryDirectory(prefix='rust-vim-ex-pty-') as directory:
        root = Path(directory)
        path = root / 'input'
        path.write_bytes(original if initial is None else initial)
        if 'transfer-source' in command:
            (root / 'transfer-source').write_bytes(b'second\n')
        if 'warn-source' in command:
            (root / "'warn-source'").write_bytes(original)
        if '**/nested' in command:
            (root / 'dir').mkdir()
            (root / 'dir/nested').write_bytes(original)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        path_argument = str(path.name if relative else path)
        arguments = [reference, '-u', 'NONE', '-N', '-n', '-i', 'NONE', '-c', 'set encoding=utf-8', path_argument] if native else [str(binary), path_argument]
        if native and initial is not None:
            arguments[1:1] = ['--cmd', 'set fencs=utf-8,cp932,euc-jp,latin1']
        process = subprocess.Popen(arguments, cwd=root, stdin=slave, stdout=slave, stderr=slave,
                                   env={**os.environ, 'TERM': 'xterm-256color'})
        data = bytearray()

        def receive():
            if select.select([master], [], [], .02)[0]:
                try:
                    data.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO or process.poll() is None:
                        raise

        def token(value):
            deadline = time.monotonic() + 10
            while value not in data:
                assert process.poll() is None and time.monotonic() < deadline, (native, command, data[-1000:])
                receive()

        def pump(seconds):
            deadline = time.monotonic() + seconds
            while time.monotonic() < deadline and process.poll() is None:
                receive()

        try:
            token(ready if ready is not None else '日'.encode() if initial is None else b'<80>' if b'\x80' in initial else 'ÿ'.encode())
            data.clear()
            os.write(master, b'iX')
            token(b'X')
            os.write(master, b'\x1b')
            # 両実装で実際の端末Escape timeoutが完了してからExを入力する。
            pump(1.2)
            payload = ':' + command + '\r'
            if after is not None:
                payload += ':' + after + '\r'
            os.write(master, payload.encode())
            if command == "set sh= | wq! 'literal'":
                token(b'Press ENTER' if native else '終'.encode())
                assert process.poll() is None, ('warning exit skipped acknowledgement', native)
                assert (root / "'literal'").read_bytes() == edited
                os.write(master, b'\r')
            if failure:
                pump(.6)
                assert process.poll() is None, ('failed write executed quit!', native, command)
                os.write(master, b'\r:q!\r')
            deadline = time.monotonic() + 10
            while process.poll() is None:
                assert time.monotonic() < deadline, ('Ex did not exit', native, command, data[-1200:])
                receive()
            assert process.wait() == 0, (native, command, data[-1200:])
            actual = {str(file.relative_to(root)): file.read_bytes() for file in root.rglob('*') if file.is_file()}
            assert actual == expected, (native, command, actual, expected)
            assert termios.tcgetattr(slave) == before, (native, command, 'terminal state')
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


for command, expected, failure in fixtures:
    run(command, expected, failure, native=True)
    run(command, expected, failure, native=False)
for native in [True, False]:
    run('w %:p | q', {'input': edited}, False, native=native, relative=True)
print(f'pty Ex: {len(fixtures) + 1} full-name/abbreviation/save-chain/filename/failure cases matched Vim 8.2; terminal restored')

for native in [True, False]:
    run('s/CODEC/CODEC_CHANGED/ | wq', {'input': b'XCODEC_CHANGED_SOURCE_\x80_END\n'}, False,
        native=native, initial=b'CODEC_SOURCE_\x80_END\n')
    run('s/¢/£/ | wq', {'input': b'XCODEC_SOURCE_\x80\xa1\xf2_END\n'}, False,
        native=native, initial=b'CODEC_SOURCE_\x80\xa1\xf1_END\n')
    run('s/CODEC/CODEC_CHANGED/ | wq', {'input': b'XCODEC_CHANGED_SOURCE_\x80\x8f\xa2\xf1_END\n'}, False,
        native=native, initial=b'CODEC_SOURCE_\x80\x8f\xa2\xf1_END\n')
    run('s/〜/−/ | wq', {'input': b'XCODEC_SOURCE_\x80\xa1\xdd_END\n'}, False,
        native=native, initial=b'CODEC_SOURCE_\x80\xa1\xc1_END\n')
    initial = b'CODEC_SOURCE_\xff_END\n'
    expected = b'XCODEC_SOURCE_\xbf_END\n' if native else initial
    run(r'%s/\(.\)/\U\1/g | wq!', {'input': expected}, not native, native=native, initial=initial)
print('pty codec: 4 complete saves matched; 1 designed Latin1 refusal verified; terminal restored')


overlong_fixtures = [
    (b'A\xc0\x80B\n', b'<', b'XA\xc0\x80B\n', False),
    (b'A\xc1\x80B\n', b'@', b'XA\xc1\x80B\n', False),
    (b'A\xc0\x8aB\n', b'<', b'XA\xc0\x8aB\n', False),
    (b'A\xc0\x8dB\n', b'<', b'XA\xc0\x8dB\n', False),
    (b'\xef\xbb\xbfA\xc1\x80B\r\n', b'@', b'\xef\xbb\xbfXA\xc1\x80B\r\n', False),
    (b'A\xc1\x80\xc0', b'@', b'A\xc1\x80\xc0', True),
    (b'\xef\xbb\xbf', b'~', b'\xef\xbb\xbfX\n', False),
]
for initial, ready, expected, failure in overlong_fixtures:
    for native in [True, False]:
        run('wq', {'input': expected}, failure, native=native, initial=initial, ready=ready)
print('pty overlong codec: 6 complete saves and 1 readonly preservation matched; terminal restored')


overlong_replacement_fixtures = [
    (b'A\xc1\x80B\n', b'@', r's/\(.\)/[\1]/g | wq', b'[X][A][@][B]\n'),
    (b'A\xc0\x8aB\n', b'<', r'%s/./[&]/g | wq', b'[X][A][\0][B]\n'),
    (b'A\xc0\x8dB\n', b'<', r'%s/./[&]/g | wq', b'[X][A][\n][B]\n'),
    (b'A\xc1\x9cB\n', b'\\', r'%s/./[&]/g | wq', b'[X][A][][B]\n'),
    (b'A\xc1\x9cB\n', b'\\', r's/A\(.\)B/\u\1\r/ | wq', b'X\r\n'),
    (b'A\xc1\x81B\n', b'A', r's/\(.*\)/\L&/ | wq', b'xaab\n'),
    (b'A\xc0\x80B\n', b'<', r'%s/./[&]/g | wq', b'[X][A]\xc0\x80B\n'),
]
for initial, ready, command, expected in overlong_replacement_fixtures:
    for native in [True, False]:
        run(command, {'input':expected}, False, native=native, initial=initial, ready=ready)
print('pty overlong replacements: 7 complete saves matched; terminal restored')


normal_fixtures = [
    ('normal! xx', b'\n'),
    ('normal! i!', '!X日\n'.encode()),
    ('normal A!', 'X日!\n'.encode()),
    ('1normal! o!', 'X日\n!\n'.encode()),
    ('%normal! dd', b''),
    ('normal! i! |', '! |X日\n'.encode()),
]
for command, expected in normal_fixtures:
    for native in [True,False]:
        run(command, {'input':expected}, False, native=native, after='wq')
print('pty Ex normal: 6 complete saves with queued following commands matched; terminal restored')


counted_normal_fixtures = [
    ('normal! 3i!', 'wq', '!!!X日\n'.encode()),
    ('%normal! 2o!', 'wq', 'X日\n!\n!\n'.encode()),
    ('%normal! 3i!', 'normal! u\r:wq', 'X日\n'.encode()),
]
for command, after, expected in counted_normal_fixtures:
    for native in [True,False]:
        run(command, {'input':expected}, False, native=native, after=after)
print('pty counted Ex normal: 3 complete saves and a single undo matched; terminal restored')


global_fixtures = [
    ('g/日/d', 'wq', b'y\n'),
    ('v/日/d', 'wq', 'X日1\n日2\n'.encode()),
    ('g!/日/d', 'wq', 'X日1\n日2\n'.encode()),
    ('g/日/normal! A!', 'wq', 'X日1!\ny\n日2!\n'.encode()),
    ('g/日/t$', 'wq', 'X日1\ny\n日2\nX日1\n日2\n'.encode()),
    ('g/日/m0', 'wq', '日2\nX日1\ny\n'.encode()),
    ('g/日/v/2/d', 'wq', 'y\n日2\n'.encode()),
    ('g/日/normal! 3i!', 'normal! u\r:wq', 'X日1\ny\n日2\n'.encode()),
    ('g/日/w', 'wq', 'X日1\ny\n日2\n'.encode()),
]
for command, after, expected in global_fixtures:
    for native in [True,False]:
        run(command, {'input':expected}, False, native=native,
            initial='日1\ny\n日2\n'.encode(), ready='日'.encode(), after=after)
print('pty Ex global: 9 complete saves with following commands matched; terminal restored')


raw_visual_case_fixtures = [
    (b'A\xc1\x80B\n', b'xa\xc1\x80b\n'),
    (b'A\xc1\x81B\n', b'xaa\x81B\n'),
]
for initial, expected in raw_visual_case_fixtures:
    for native in [True,False]:
        run('normal! Vu', {'input':expected}, False, native=native,
            initial=initial, ready=b'A', after='wq')
print('pty raw Visual lowercase: 2 complete saves matched; terminal restored')
