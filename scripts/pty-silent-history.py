#!/usr/bin/env python3
"""Compare silent undo, history movement and history lists with fixed Vim."""
import importlib.util
import json
from pathlib import Path
import sys

spec = importlib.util.spec_from_file_location(
    'observer', Path(__file__).resolve().with_name('pty-global-read-report.py'))
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
observer.OTHER = b''

body = b'first\nsecond\nthird\n'
modified = b'x' + body
change = b'ix\x1b'
readonly = change + b':set nomodified readonly\r'
unmodifiable = change + b':set nomodifiable\r'
number = b'|set number'

# Each case checks saved text as well as whether the command after the bar ran.
cases = [
    ('undo', change, b':silent undo', body, False, None),
    ('undo-bang', change, b':silent! undo', body, False, None),
    ('undo-earliest', b'', b':silent undo' + number, body, True, None),
    ('undo-earliest-bang', b'', b':silent! undo' + number, body, True, None),
    ('undo-absolute', change, b':silent undo 0' + number, body, True, None),
    ('earlier', change, b':silent earlier 1' + number, body, True, None),
    ('later', change + b'u', b':silent later 1' + number, modified, True, None),
    ('undolist', change, b':silent undolist' + number, modified, True, None),
    ('undolist-empty', b'', b':silent! undolist' + number, body, True, None),
    ('readonly', readonly, b':silent undo', body, False, None),
    ('readonly-absolute', readonly, b':silent undo 0', body, False, None),
    ('absolute-with-print', change, b':2p|silent undo 0' + number, body, True, 'second'),
    ('list-with-print', change, b':2p|silent undolist' + number, modified, True, 'second'),
    ('older-file', change, b':silent earlier 1f' + number, body, True, None),
    ('older-time', change, b':silent earlier 1s' + number, body, True, None),
    ('newer-boundary', change, b':silent later 5' + number, modified, True, None),
    ('backwards', change, b':silent 2,1undo' + number, body, True, None),
    ('backwards-bang', change, b':silent! 2,1undo' + number, body, True, None),
    ('negative-address-bang', change, b':silent! -2undo' + number, modified, False, None),
    ('mark-address-bang', change, b":silent! 'aundo" + number, modified, False, None),
    ('ordinary-tail', change, b':silent undo|undo', body, False, 'Already at oldest change'),
    ('normal-undo', change + b':nmap Q :undo<CR>\r', b':silent normal Q', body, False, None),
    ('normal-undolist', change + b':nmap Q :undolist<CR>\r',
     b':silent normal Q', modified, False, None),
]
errors = [
    ('absolute-missing', change, b'undo 99', 'E830: Undo number 99 not found'),
    ('absolute-large', change, b'undo 999999999999999999999999999999',
     f'E830: Undo number {sys.maxsize} not found'),
    ('absolute-trailing', change, b'undo 0x', 'E488: Trailing characters: x'),
    ('unmodifiable', unmodifiable, b'undo', "E21: Cannot make changes, 'modifiable' is off"),
    ('earlier-invalid', change, b'earlier 1x', 'E475: Invalid argument: 1x'),
    ('later-invalid', change, b'later -1', 'E475: Invalid argument: -1'),
    ('undolist-invalid', change, b'undolist x', 'E488: Trailing characters: x'),
]
for name, setup, command, footer in errors:
    cases.extend([
        (name, setup, b':silent ' + command + number, modified, False, footer),
        (name + '-bang', setup, b':silent! ' + command + number, modified, True, None),
    ])
cases.extend([
    ('raw-undo', change, b':silent undo 0\x16\xff' + number,
     modified, False, 'E488: Trailing characters: ÿ'),
    ('raw-undolist', change, b':silent undolist \x16\xff' + number,
     modified, False, 'E488: Trailing characters: ÿ'),
    ('raw-earlier', change, b':silent earlier 0\x16\xff' + number,
     modified, False, 'E475: Invalid argument: 0ÿ'),
])

output = observer.ROOT / 'target/silent-history-pty.json'
output.parent.mkdir(parents=True, exist_ok=True)
observations = []
fields = ('post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
for name, setup, command, saved, numbered, footer in cases:
    expected_footer = footer or command.decode()

    def ready(screen):
        return (screen['rows'][-1] == expected_footer
                and screen['rows'][0].startswith('  1 ') == numbered)

    native, rust = [
        observer.observe((name, body, setup, command + b'\r', False), b'', is_native,
                         following=[b'j', b'\x0c'], disable_viminfo=True,
                         cleanup=b':set modifiable noreadonly\r', ready=ready)
        for is_native in (True, False)
    ]
    differences = [field for field in fields if native[field] != rust[field]]
    observations.append({'name': name, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps({'vim_version': observer.VERSION, 'observations': observations}))
    print(name, differences, flush=True)
    for result in (native, rust):
        assert bytes(result['saved']) == saved and bytes(result['source']) == body, name
        assert result['exit'] == 0 and result['restored'], name

assert not any(row['differences'] for row in observations)
print(f'Silent history: {len(observations)} Native/Main PTY pairs matched', flush=True)
