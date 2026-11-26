#!/usr/bin/env python3
"""固定Vimとsilent修飾付きenew、quitの画面、保存、終了を比較する。"""
import errno
import fcntl
import importlib.util
import json
import os
from pathlib import Path
import pty
import select
import struct
import subprocess
import tempfile
import termios
import time

spec = importlib.util.spec_from_file_location(
    'observer', Path(__file__).resolve().with_name('pty-global-read-report.py'))
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
observer.OTHER = b'loaded\nnext\n'

body = b'first\nsecond\nthird\n'
modified = b'x' + body
change = b'ix\x1b'
autowrite = b':set awa\r' + change
bad_encoding = b':set awa fenc=does-not-exist\r' + change
refusal = 'E37: No write since last change (add ! to override)'
trailing = 'E488: Trailing characters: extra'
prompt = 'Press ENTER or type command to continue'
range_prompt = 'Backwards range given, OK to swap (y/n)?'
cases = [
    ('enew', b'', b':silent enew', b''),
    ('enew-bang', b'', b':silent! enew', b''),
    ('enew-forced', change, b':silent enew!', b''),
    ('enew-refused', change, b':silent enew|set number', modified),
    ('enew-refused-bang', change, b':silent! enew|set number', modified),
    ('enew-prior', b'', b':1p|silent enew', b''),
    ('enew-autowrite', autowrite, b':silent enew', b''),
    ('enew-then-print', b'', b':1p|silent enew|p', b''),
    ('enew-then-set', b'', b':1p|silent enew|set number', b''),
    ('enew-autowrite-prior', autowrite, b':1p|silent enew|set number', b''),
    ('enew-autowrite-then-print', autowrite, b':1p|silent enew|p', b''),
    ('enew-invalid-range-bang', b'', b':silent! 1enew|set number', body),
    ('quit-invalid-range-bang', b'', b':silent! %quit|set number', body),
    ('quit-zero-count', b'', b':silent quit 0|set number', body),
    ('quit-zero-count-bang', b'', b':silent! quit 0|set number', body),
    ('quit-plain-extra', change, b':q! 1extra|set number', modified),
    ('quit-plain-zero', change, b':q! 0extra|set number', modified),
    ('quit-plain-window-range', change, b':2q! 0|set number', modified),
    ('quit-plain-quoted-bar', b'', b':q e\\\\|tail|set number', body),
]
for command in (b'enew', b'quit'):
    name = command.decode()
    if command == b'quit':
        cases.extend([
            ('quit-refused', change, b':silent quit|set number', modified),
            ('quit-refused-bang', change, b':silent! quit|set number', modified),
        ])
    cases.extend([
        (f'{name}-save-error', bad_encoding, b':silent ' + command + b'|set number', modified),
        (f'{name}-prior-save-error', bad_encoding,
         b':1p|silent ' + command + b'|set number', modified),
        (f'{name}-save-error-bang', bad_encoding, b':silent! ' + command + b'|set number', modified),
        (f'{name}-invalid', b'', b':silent ' + command + b' extra|set number', body),
        (f'{name}-invalid-bang', b'', b':silent! ' + command + b' extra|set number', body),
    ])
exit_cases = [
    ('quit', b'', b':silent quit', body),
    ('quit-bang', b'', b':silent! quit', body),
    ('quit-forced', change, b':silent quit!', body),
    ('quit-autowrite', autowrite, b':silent quit', modified),
    ('quit-window-zero', b'', b':0q', body),
    ('quit-large-count', b'', b':q 9223372036854775808999', body),
    ('quit-reverse-confirmed', change, b':1,0q! | set number\ry', body),
    ('quit-reverse-silent', change, b':silent 1,0q!', body),
]
confirm = {
    'enew-then-print': ('first', 'E749: empty buffer'),
    'enew-autowrite-then-print': ('xfirst', 'E749: empty buffer'),
    'enew-save-error': ('E213: Cannot convert', refusal),
    'enew-prior-save-error': ('xfirst', 'E213: Cannot convert', refusal),
    'quit-save-error': ('E213: Cannot convert', refusal),
    'quit-prior-save-error': ('xfirst', 'E213: Cannot convert', refusal),
}
footer_errors = {
    'enew-refused': refusal, 'quit-refused': refusal,
    'enew-invalid': trailing, 'quit-invalid': trailing,
    'quit-zero-count': 'E939: Positive count required',
    'quit-plain-extra': 'E488: Trailing characters: extra',
    'quit-plain-zero': 'E939: Positive count required',
    'quit-plain-window-range': 'E16: Invalid range',
    'quit-plain-quoted-bar': r'E488: Trailing characters: e\|tail',
}
stops_before_tail = {'enew-invalid-range-bang', 'quit-invalid-range-bang'}


def numbered(screen):
    first = screen['rows'][0]
    return first == '  1' or first.startswith('  1 ')


def runs_number_tail(name, command):
    return (command.endswith(b'|set number') and name not in footer_errors
            and name not in confirm and name not in stops_before_tail)


def ready_for(screen, name, command, saved):
    rows = screen['rows']
    if name in confirm:
        return prompt in rows
    if name in footer_errors:
        return rows[-1] == footer_errors[name]
    if runs_number_tail(name, command):
        return numbered(screen)
    expected = saved.decode().splitlines() or ['']
    return rows[:len(expected)] == expected and screen['cursor'][1] < len(expected)


def observe_exit(name, setup, command, native):
    with tempfile.TemporaryDirectory(prefix='rv-silent-quit-') as directory:
        source = Path(directory) / 'source'
        source.write_bytes(body)
        master, slave = pty.openpty()
        process = None
        raw = bytearray()

        def pump():
            if select.select([master], [], [], 0.02)[0]:
                try:
                    raw.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO:
                        raise

        def range_question_visible():
            screen = json.loads(subprocess.check_output(
                [observer.SCREEN, '--full'], input=bytes(raw), timeout=5))
            return any(''.join(row).rstrip() == range_prompt for row in screen['grid'])

        try:
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
            before = termios.tcgetattr(slave)
            args = ([observer.VIM, '-Nu', 'NONE', '-N', '-n'] if native else [observer.BINARY])
            process = subprocess.Popen(
                args + ['-i', 'NONE', str(source)], stdin=slave, stdout=slave, stderr=slave,
                env={**os.environ, 'TERM': 'xterm-256color'})
            deadline = time.monotonic() + 5
            frame_end = b'\x1b[?25h' if native else b'\x1b[?25h\x1b[?2026l'
            while termios.tcgetattr(slave)[3] & termios.ISIG or not raw.endswith(frame_end):
                assert time.monotonic() < deadline and process.poll() is None, (name, raw)
                pump()
            command_offset = len(raw)
            command, separator, response = command.partition(b'\r')
            os.write(master, setup + command + b'\r')
            range_question = False
            if separator:
                deadline = time.monotonic() + 5
                observed = command_offset
                while not range_question:
                    assert time.monotonic() < deadline and process.poll() is None, (name, native)
                    pump()
                    if len(raw) != observed:
                        observed = len(raw)
                        range_question = range_question_visible()
                os.write(master, response)
            deadline = time.monotonic() + 5
            while process.poll() is None and time.monotonic() < deadline:
                pump()
            while select.select([master], [], [], 0)[0]:
                pump()
            return {
                'exit': process.poll(), 'saved': list(source.read_bytes()),
                'restored': termios.tcgetattr(slave) == before,
                'reported_write': b'written' in observer.plain(raw[command_offset:]),
                'range_question': range_question or range_question_visible(),
                'raw': list(raw),
            }
        finally:
            if process is not None and process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)


output = Path(os.environ.get('RV_ENEW_QUIT_PTY_OBSERVATIONS', observer.ROOT / 'target/silent-enew-quit-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('silent-enew-quit-native.json').read_text(encoding='utf-8'))
results = []


def record(name, native, rust, fields):
    differences = [field for field in fields if native[field] != rust[field]]
    results.append({'name': name, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps({'vim_version': observer.VERSION, 'observations': results}))
    print(name, differences, flush=True)
    expected = fixed.pop(name)
    for editor, result in [('native', native), ('rust', rust)]:
        snapshot = {field: result[field] for field in fields}
        assert snapshot == expected, ('fixed enew and quit', name, editor, expected, snapshot)


for name, setup, command, saved in cases:
    source = modified if setup == autowrite else body
    native, rust = [
        observer.observe((name, body, setup, command + b'\r', False), b'', is_native,
                         following=[b'j', b'\x0c'], disable_viminfo=True, expected_source=source,
                         ready=lambda screen: ready_for(screen, name, command, saved))
        for is_native in (True, False)
    ]
    record(name, native, rust,
           ('post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored'))
    for result in (native, rust):
        assert bytes(result['saved']) == saved and bytes(result['source']) == source, name
        assert result['exit'] == 0 and result['restored'], name
        screen = result['post']
        assert (prompt in screen['rows']) == (name in confirm), (name, screen)
        for text in confirm.get(name, ()):
            assert any(text in row for row in screen['rows']), (name, screen)
        if name in footer_errors:
            assert screen['rows'][-1] == footer_errors[name], (name, screen)
        assert numbered(screen) == runs_number_tail(name, command), name

for name, setup, command, saved in exit_cases:
    native, rust = [observe_exit(name, setup, command, is_native) for is_native in (True, False)]
    record(name, native, rust, ('exit', 'saved', 'restored', 'reported_write', 'range_question'))
    for result in (native, rust):
        assert result['exit'] == 0 and result['restored'], (name, result)
        assert bytes(result['saved']) == saved and not result['reported_write'], (name, result)
        assert result['range_question'] == (name == 'quit-reverse-confirmed'), name

assert not fixed, ('unused fixed enew and quit cases', list(fixed))
assert not any(row['differences'] for row in results)
print(f'Silent enew/quit: {len(results)} Native/Main PTY pairs matched', flush=True)
