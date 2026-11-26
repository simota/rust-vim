#!/usr/bin/env python3
"""Exのsilent付き保存を固定Vimの画面と書き込み先のバイトで比較する。"""
import importlib.util
import json
from pathlib import Path

observer_path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('observer', observer_path)
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
other = observer.OTHER = b'previous\n'
body = b'first\nsecond\nthird\n'
edited = body[1:]
numbered = 'numbered'
prompt = 'prompt'
cases = [
    ('write-existing', b'', b':silent write <other>|set number', body, other, None, 'E13:'),
    ('write-existing-bang', b'', b':silent! write <other>|set number', body, other, None, numbered),
    ('write-new-copy', b'', b':silent write <other>.copy|set number', body, other, body, numbered),
    ('write-forced-copy', b'', b':silent write! <other>|set number', body, body, None, numbered),
    ('write-with-edits', b'x', b':silent write! <other>.copy', edited, other, edited, None),
    ('append-existing', b'', b':silent write >> <other>|set number', body, other + body, None, numbered),
    ('write-current', b'', b':silent write', body, other, None, None),
    ('readonly', b':set ro\r', b':silent w|set number', body, other, None, 'E45:'),
    ('readonly-bang', b':set ro\r', b':silent! w|set number', body, other, None, numbered),
    ('range-error-bang', b'', b':silent! 9w <other>.copy|set number', body, other, None, None),
    ('option-error-bang', b'', b':silent! w ++unknown <other>.copy|set number', body, other, None, None),
    ('missing-directory', b'', b':silent w <other>/missing|set number', body, other, None, 'E212:'),
    ('missing-directory-bang', b'', b':silent! w <other>/missing|set number', body, other, None, numbered),
    ('prior-print-success', b'', b':1p|silent w <other>.copy|2p', body, other, body, prompt),
    ('prior-print-error', b'', b':1p|silent w <other>|2p', body, other, None, prompt),
    ('prior-print-error-bang', b'', b':1p|silent! w <other>|2p', body, other, None, prompt),
    ('prior-print-no-tail', b'', b':1p|silent w <other>.copy', body, other, body, None),
    ('append-missing', b'', b':silent w >> <other>.copy|set number', body, other, None, 'E212:'),
    ('append-missing-bang', b'', b':silent! w >> <other>.copy|set number', body, other, None, numbered),
    ('wrapped-error', b'', b':silent w ' + b' ' * 80 + b'<other>|set number', body, other, None, prompt),
    ('wrapped-success', b'', b':silent w ' + b' ' * 80 + b'<other>.copy|set number',
     body, other, body, numbered),
    ('wq-fail', b'', b':silent wq <other>|set number', body, other, None, 'E13:'),
    ('wq-fail-bang', b'', b':silent! wq <other>|set number', body, other, None, numbered),
    ('mapped-success', b':nmap Q :w<CR>\r', b':silent normal Q', body, other, None, None),
    ('mapped-readonly', b':set ro\r:nmap Q :w<CR>x\r', b':silent normal Q', body, other, None, 'E45:'),
    ('mapped-readonly-bang', b':set ro\r:nmap Q :w<CR>x\r', b':silent! normal Q', edited, other, None, None),
    ('range-reverse', b'', b':silent 3,1write <other>.copy', body, other, body, None),
    ('range-reverse-bang', b'', b':silent! 3,1write <other>.copy', body, other, body, None),
    ('range-partial', b'', b':silent 1,2w <other>.copy|set number', body, other, b'first\nsecond\n', numbered),
    ('range-partial-current-bang', b'', b':silent! 1w|set number', body, other, None, numbered),
    ('filename-modifier', b'', b':1p|silent w %:p:h/other.copy|2p', body, other, body, prompt),
    ('two-writes', b'', b':1p|silent w <other>.copy|silent w! <other>|2p', body, body, body, prompt),
    ('wq-modified-copy', b'x', b':silent wq <other>.copy|set number', edited, other, edited, prompt),
    ('wq-modified-copy-bang', b'x', b':silent! wq <other>.copy|set number', edited, other, edited, numbered),
]


def ready_for(name, expected, saved):
    if name == 'prior-print-no-tail':
        return lambda screen: screen['rows'][-1] == 'first'
    if expected == numbered:
        first = '  1 ' + saved.splitlines()[0].decode()
        return lambda screen: screen['rows'][0] == first
    if expected == prompt:
        return lambda screen: 'Press ENTER or type command to continue' in screen['rows']
    if expected:
        return lambda screen: any(expected in row for row in screen['rows'])
    first = saved.splitlines()[0].decode()
    return lambda screen: (screen['rows'][-1].startswith(':silent')
                           and screen['rows'][0] == first
                           and screen['cursor'][1] < len(saved.splitlines()))


output = observer.ROOT / 'target/silent-write-pty.json'
output.parent.mkdir(parents=True, exist_ok=True)
fields = ('during', 'post', 'acknowledged', 'following', 'saved', 'source', 'targets', 'exit', 'restored')
results = []
for name, setup, command, saved, target, copy, completion in cases:
    case = (name, body, setup, command + b'\r', False)
    native, rust = [
        observer.observe(case, b'', side, following=[b'j', b'\x0c'], disable_viminfo=True,
                         ready=ready_for(name, completion, saved), target_files=('other', 'other.copy'),
                         initial_size=(24, 120 if name.startswith('wq-modified-copy') else 80),
                         wait_for_raw=True)
        for side in (True, False)
    ]
    differences = [field for field in fields if native[field] != rust[field]]
    results.append({'name': name, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps({'vim_version': observer.VERSION, 'observations': results}))
    for result in (native, rust):
        assert bytes(result['saved']) == saved and bytes(result['source']) == body, name
        assert result['targets'] == {'other': list(target), 'other.copy': None if copy is None else list(copy)}, name
        assert result['exit'] == 0 and result['restored'], name
    print(name, differences, flush=True)
assert not any(row['differences'] for row in results)
print(f'Silent write: {len(results)} Native/Main PTY pairs matched', flush=True)
