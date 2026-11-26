#!/usr/bin/env python3
"""シェル実行で代替画面を切り替えないときの入力と再描画を照合する。"""
import importlib.util
import json
import os
from pathlib import Path


spec = importlib.util.spec_from_file_location(
    'observer', Path(__file__).with_name('pty-global-read-report.py'))
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
observer.OTHER = b'other\n'
output = Path(os.environ.get('RV_SHELL_ACK_RETAINED_OBSERVATIONS',
                             observer.ROOT / 'target/shell-ack-retained-screen.json'))
body = b'first\nsecond\nthird\n'
prompt = 'Press ENTER or type command to continue'


def enter_if_waiting(screen):
    return b'\r' if prompt in screen['rows'] else b''


cases = [
    ('query', b':!true', b':', [b'set nu?', b'\r', enter_if_waiting, b':set nu?\r']),
    ('setting', b':!true', b':', [b'set nu', b'\r', b':set nu?\r']),
    ('print', b':!true', b':', [b'print', b'\r', enter_if_waiting, b':set nu?\r']),
    ('print-page', b':!true', b':', [b'1,2print', b'\r', enter_if_waiting, b':set nu?\r']),
    ('cancel', b':!true', b':', [b'set nu', b'\x1b', b':set nu?\r']),
    ('bad-command', b':!true', b':', [b'badcommand', b'\r']),
    ('child-output', b':!printf "child-one\\nchild-two\\n"', b':',
     [b'set nu?', b'\r', enter_if_waiting, b':set nu?\r']),
    ('search', b':!true', b'/', [b'second', b'\r', enter_if_waiting, b':set nu?\r']),
    ('search-backward', b':!true', b'?', [b'third', b'\r', enter_if_waiting, b':set nu?\r']),
    ('wrapped', b':!true', b':',
     [b'set' + b' ' * 78 + b'nu?', b'\r', enter_if_waiting, b':set nu?\r']),
    ('out-and-exit', b':!printf "child\\n"; exit 7', b':',
     [b'set nu?', b'\r', enter_if_waiting, b':set nu?\r']),
    ('search-no-match', b':!true', b'/', [b'absent', b'\r', enter_if_waiting, b':set nu?\r']),
    ('incsearch', b':!printf "child-one\\nchild-two\\n"', b'/',
     [b'secon', b'd', b'\r', enter_if_waiting, b':set nu?\r']),
    ('incsearch-cancel', b':!printf "child-one\\nchild-two\\n"', b'/',
     [b'second', b'\x1b', b':set nu?\r']),
    ('no-enter-query', b':!printf "child\\n"', b':',
     [b'set nu?', b'\r', enter_if_waiting, b':set nu?\r']),
    ('no-enter-search', b':!printf "child\\n"', b'/',
     [b'second', b'\r', enter_if_waiting, b':set nu?\r']),
    ('no-enter-error', b':!printf "child\\n"', b'?',
     [b'absent', b'\r', enter_if_waiting, b':set nu?\r']),
    ('no-enter-incsearch', b':!printf "child\\n"', b'/',
     [b'secon', b'd', b'\r', enter_if_waiting, b':set nu?\r']),
]
fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('shell-ack-retained-screen-native.json').read_text(encoding='utf-8'))
results = []
output.parent.mkdir(parents=True, exist_ok=True)
for name, command, key, following in cases:
    options = b't_ti=' if name.startswith('no-enter-') else b't_ti= t_te='
    if 'incsearch' in name:
        options += b' incsearch'
    case = (name, body, b':set ' + options + b'\r', command + b'\r', False)
    record = {'name': name}
    for label, native in [('native', True), ('rust', False)]:
        result = observer.observe(case, b'', native, following=following,
                                  acknowledgement=key, disable_viminfo=True)
        record[label] = {field: result[field] for field in fields}
    native = record['native']
    assert prompt in native['post']['rows'], record
    assert native['acknowledged']['rows'][-1] == key.decode(), record
    assert any(native['acknowledged']['rows'][:-1]), record
    assert native['source'] == native['saved'] == list(body), record
    assert native['exit'] == 0 and native['restored'], record
    differences = [field for field in fields if native[field] != record['rust'][field]]
    results.append({**record, 'differences': differences})
    output.write_text(json.dumps(results, ensure_ascii=False))
    print(name, differences, flush=True)
    expected_state = fixed.pop(name)
    for editor, state in zip(('native', 'rust'), (record['native'], record['rust']), strict=True):
        snapshot = {field: state[field] for field in ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')}
        assert snapshot == expected_state, ('fixed shell-ack-retained-screen', name, editor, expected_state, snapshot)

assert len(results) == 18 and not any(record['differences'] for record in results)
assert not fixed, ('unused fixed terminal observations', list(fixed))
