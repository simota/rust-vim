#!/usr/bin/env python3
"""Compare command and search input accepted at the shell's hit-enter prompt."""
import importlib.util
import json
import os
from pathlib import Path


spec = importlib.util.spec_from_file_location(
    'observer', Path(__file__).with_name('pty-global-read-report.py'))
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
observer.OTHER = b'other\n'
output = Path(os.environ.get('RV_SHELL_ACK_COMMAND_LINE_OBSERVATIONS',
                             observer.ROOT / 'target/shell-ack-command-line.json'))
body = b'first\nsecond\nthird\n'
prompt = 'Press ENTER or type command to continue'


def enter_if_waiting(screen):
    return b'\r' if prompt in screen['rows'] else b''


cases = [
    ('query', b'', b':!true', b':', [b'set nu?', b'\r', b':set nu?\r']),
    ('setting', b'', b':!true', b':', [b'set nu', b'\r', b':set nu?\r']),
    ('cancel', b'', b':!true', b':', [b'set nu', b'\x1b', b':set nu?\r']),
    ('print', b'', b':!true', b':', [b'print', b'\r', b':set nu?\r']),
    ('empty-command', b'', b':!true', b':', [b'\r', b':set nu?\r']),
    ('failure', b'', b':!exit 7', b':', [b'set nu?', b'\r', b':set nu?\r']),
    ('empty-shell', b':set sh=\r', b':silent !true', b':', [b'set nu?', b'\r', b':set nu?\r']),
    ('search', b'', b':!true', b'/', [b'second', b'\r', b':set nu?\r']),
    ('search-backward', b'', b':!true', b'?', [b'third', b'\r', b':set nu?\r']),
    ('search-cancel', b'', b':!true', b'/', [b'second', b'\x1b', b':set nu?\r']),
    ('incsearch', b':set incsearch\r', b':!true', b'/', [b'sec', b'ond', b'\r', b':set nu?\r']),
    ('incsearch-cancel', b':set incsearch\r', b':!true', b'/', [b'second', b'\x1b', b':set nu?\r']),
    ('no-match', b'', b':!true', b'/', [b'absent', b'\r']),
    ('bad-command', b'', b':!true', b':', [b'badcommand', b'\r']),
    ('no-match-idle', b'', b':!true', b'/', [b'absent', b'\r', 1.1]),
    ('bad-command-edit', b'', b':!true', b':', [b'badcommand', b'\r', b'jx', 1.1]),
    ('no-match-buffered-ex', b'', b':!true', b'/', [b'absent', b'\r:set nu?\r', 1.1]),
    ('no-match-interrupt', b'', b':!true', b'/', [b'absent', b'\r', b'\x03']),
    ('no-match-resize', b'', b':!true', b'/', [b'absent', b'\r', (30, 95)]),
    ('no-leave-query', b':set t_te=\r', b':!printf "child\\n"', b':', [b'set nu?', b'\r']),
    ('no-leave-search', b':set t_te=\r', b':!printf "child\\n"', b'/', [b'second', b'\r']),
    ('no-leave-error', b':set t_te=\r', b':!printf "child\\n"', b'?', [b'absent', b'\r', 1.1]),
    ('print-page', b'', b':!true', b':', [b'1,2print', b'\r', enter_if_waiting, b':set nu?\r']),
    ('wrapped', b'', b':!true', b':', [b'set' + b' ' * 78 + b'nu?', b'\r', enter_if_waiting, b':set nu?\r']),
]
fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('shell-ack-command-line-native.json').read_text(encoding='utf-8'))
results = []
output.parent.mkdir(parents=True, exist_ok=True)
for name, prelude, command, key, following in cases:
    case = (name, body, prelude, command + b'\r', False)
    saved = b'first\necond\nthird\n' if name == 'bad-command-edit' else body
    record = {'name': name}
    for label, native in [('native', True), ('rust', False)]:
        result = observer.observe(case, b'', native, following=following, acknowledgement=key,
                                  disable_viminfo=True)
        record[label] = {field: result[field] for field in fields}
    native = record['native']
    assert prompt in native['post']['rows'], record
    assert native['acknowledged']['rows'] == [''] * 23 + [key.decode()], record
    assert native['source'] == list(body) and native['saved'] == list(saved), record
    assert native['exit'] == 0 and native['restored'], record
    differences = [field for field in fields if native[field] != record['rust'][field]]
    results.append({**record, 'differences': differences})
    output.write_text(json.dumps(results, ensure_ascii=False))
    print(name, differences, flush=True)
    expected = fixed.pop(record['name'])
    for editor in ('native', 'rust'):
        state = {field: record[editor][field] for field in ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')}
        assert state == expected, ('fixed shell-ack-command-line', record['name'], editor, expected, state)

assert len(results) == 24 and not any(record['differences'] for record in results)
assert not fixed, ('unused fixed terminal observations', list(fixed))
