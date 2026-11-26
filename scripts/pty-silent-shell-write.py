#!/usr/bin/env python3
"""シェルへ書き出すExのsilent修飾を固定Vimと比較する。"""
import importlib.util
import json
import re
from pathlib import Path

observer_path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('observer', observer_path)
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
observer.OTHER = b'previous\n'
body = b'first\nsecond\nthird\n'
redirect = b'cat > <other>.copy'
chatter = b"; printf 'chatter-'stdout'\\n'; printf 'chatter-'stderr'\\n' >&2"
cases = []
for temporary in (True, False):
    route = 'temp' if temporary else 'pipe'
    setup = b':set shell=/bin/sh ' + (b'shelltemp' if temporary else b'noshelltemp') + b'\r'
    for modifier in (b'silent', b'silent!'):
        name = f'{route}-{modifier.decode()}'
        prefix = b':' + modifier + b' write !'
        cases.extend([
            (f'{name}-output', setup, prefix + redirect + chatter, body, body, 'quiet'),
            (f'{name}-status', setup, prefix + redirect + b'; exit 4', body, body, 'quiet'),
            (f'{name}-exec', setup + b':set shell=/dev/null/no-shell\r',
             prefix + b'true', body, None, 'quiet'),
            (f'{name}-range', setup, b':' + modifier + b' 2,3write !' + redirect,
             body, b'second\nthird\n', 'quiet'),
        ])

cases += [
    ('slow-write', b':set shell=/bin/sh shelltemp\r', b':silent write !sleep 0.65; ' + redirect,
     body, body, 'quiet'),
    ('before-print', b'', b':1p|silent write !' + redirect, body, body, 'quiet'),
    ('zero', b'', b':silent 0write !' + redirect, body, b'first\n', 'quiet'),
    ('reverse-range', b'', b':silent 3,2write !' + redirect, body, b'second\nthird\n', 'quiet'),
    ('empty-command', b'', b':silent write !', body, None, 'echo'),
    ('no-history', b'', b':silent write !!', body, None, 'E34'),
    ('no-history-bang', b'', b':silent! write !!', body, None, 'echo'),
    ('temp-conversion', b'', b':silent write ++enc=does-not-exist !' + redirect,
     body, None, 'conversion'),
    ('temp-conversion-bang', b'', b':silent! write ++enc=does-not-exist !' + redirect,
     body, None, 'quiet'),
    ('mapped', b":nmap Q :write !printf 'chatter-'stdout<CR>x\r", b':silent normal Q',
     body[1:], None, 'quiet'),
    ('readonly', b':set ro\r', b':silent write !' + redirect, body, body, 'quiet'),
    ('current-directory', b'', b':silent write !cat > %:p:h/other.copy', body, body, 'quiet'),
]

private_input = re.compile(r'/tmp/(?:v[A-Za-z0-9]{6}/0|rust-vim-filter-[A-Za-z0-9]{6}/input)')
fields = ('during', 'post', 'acknowledged', 'following', 'saved', 'source', 'targets', 'exit', 'restored')
output = observer.ROOT / 'target/silent-shell-write-pty.json'
output.parent.mkdir(parents=True, exist_ok=True)
results = []


def ready_for(screen, expected, finish):
    if finish == 'conversion':
        return 'Press ENTER or type command to continue' in screen['rows']
    if finish == 'echo':
        return screen['rows'][-1].startswith(':silent') and screen['cursor'][1] == 0
    if finish == 'E34':
        return screen['rows'][-1] == 'E34: No previous command'
    return (screen['rows'][-1] == '' and screen['cursor'][1] < 3
            and screen['rows'][0] == expected.splitlines()[0].decode())


for name, setup, command, saved, copied, finish in cases:
    case = (name, body, setup, command + b'\r', False)
    native, rust = [
        observer.observe(case, b'', side, following=[b'j', b'\x0c'], disable_viminfo=True,
                         ready=lambda screen: ready_for(screen, saved, finish),
                         initial_size=(24, 120 if finish == 'conversion' else 80),
                         target_files=('other', 'other.copy'), wait_for_raw=True)
        for side in (True, False)
    ]
    for result in (native, rust):
        assert bytes(result['saved']) == saved and bytes(result['source']) == body, name
        assert result['targets'] == {
            'other': list(observer.OTHER), 'other.copy': None if copied is None else list(copied),
        }, name
        assert result['exit'] == 0 and result['restored'], name
        raw = bytes(result['raw'])
        child_output = name.endswith('-output')
        assert raw.count(b'chatter-stdout') == int(
            name == 'mapped' or child_output and name.startswith('temp-')
        ), name
        assert raw.count(b'chatter-stderr') == int(child_output), name
        assert b'shell returned 4' not in raw, name
        if finish == 'conversion':
            assert sum(bool(private_input.search(row)) for row in result['post']['rows']) == 2, name
    native_post, rust_post = (
        {**result['post'], 'rows': [private_input.sub('<input>', row) for row in result['post']['rows']]}
        if finish == 'conversion' else result['post']
        for result in (native, rust)
    )
    differences = [field for field in fields if field != 'post' and native[field] != rust[field]]
    if native_post != rust_post:
        differences.append('post')
    results.append({'name': name, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps({'vim_version': observer.VERSION, 'observations': results}))
    print(name, differences, flush=True)
assert not any(row['differences'] for row in results)
print(f'Silent shell write: {len(results)} Native/Main PTY pairs matched', flush=True)
