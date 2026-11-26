#!/usr/bin/env python3
"""シェル出力を読む Ex の silent 修飾を固定 Vim と比較する。"""
import importlib.util
import json
import re
from pathlib import Path

observer_path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('observer', observer_path)
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
observer.OTHER = b'unused\n'
body = b'first\nsecond\nthird\n'
inserted = b'first\ndata\nsecond\nthird\n'
bad_shell = b':set shell=/dev/null/no-shell\r'
cases = []

for temporary in (True, False):
    route = 'temp' if temporary else 'pipe'
    setup = b':set shell=/bin/sh ' + (b'shelltemp' if temporary else b'noshelltemp') + b'\r'
    for modifier in (b'silent', b'silent!'):
        name = f'{route}-{modifier.decode()}'
        prefix = b':' + modifier + b' read !'
        for label, script, expected in (
            ('stdout', b'printf "data\\n"', inserted),
            ('nonzero', b'printf "data\\n"; exit 4', inserted),
            ('empty-failure', b'false', body),
            ('stderr', b'printf "data\\n" >&2', inserted if temporary else body),
        ):
            cases.append((f'{name}-{label}', setup, prefix + script, expected, False))
        cases.append((f'{name}-exec-error', setup + bad_shell, prefix + b'true', body,
                      temporary and modifier == b'silent'))

cases += [
    ('slow-read', b':set shell=/bin/sh shelltemp\r', b':silent read !sleep 0.65; printf "data\\n"',
     inserted, False),
    ('force-read', b'', b':silent read! printf "data\\n"', inserted, False),
    ('readonly', b':set ro\r', b':silent read !printf "data\\n"', inserted, False),
    ('addressed-number', b':set number\r', b':silent 2read !printf "data\\n"',
     b'first\nsecond\ndata\nthird\n', False),
    ('multi-address', b'', b':silent 1,2read !printf "data\\nlast\\n"',
     b'first\nsecond\ndata\nlast\nthird\n', False),
    ('zero-address', b':set noshelltemp\r', b':silent 0read !printf "data\\nlast\\n"',
     b'data\nlast\n' + body, False),
    ('before-print', b'', b':1p|silent read !printf "data\\n"', inserted, False),
    ('pipe-before-print', b':set noshelltemp\r', b':1p|silent read !printf "data\\n"', inserted, False),
    ('before-error', bad_shell, b':1p|silent read !true', body, True),
    ('before-error-bang', bad_shell, b':1p|silent! read !true', body, False),
    ('redirect-stderr', b':set shellredir=>%s\r', b':silent read !printf "data\\n" >&2', body, False),
    ('temp-child-stderr', b':set shellredir=>%s\r',
     b":silent read !printf 'chatter-'stderr >&2", body, False),
    ('pipe-child-stderr', b':set noshelltemp\r',
     b":silent read !printf 'chatter-'stderr >&2", body, False),
    ('normal-read', b':nmap Q :read !printf data<CR>x\r', b':silent normal Q',
     b'first\nata\nsecond\nthird\n', False),
    ('normal-error', bad_shell + b':nmap Q :read !true<CR>x\r', b':silent normal Q', body, True),
    ('normal-error-bang', bad_shell + b':nmap Q :read !true<CR>x\r', b':silent! normal Q', body[1:], False),
    ('wrapped-error', bad_shell, b':silent read ' + b' ' * 165 + b'!true', body, True),
    ('expand-current', b'', b':silent read !cat %', b'first\n' + body + b'second\nthird\n', False),
    ('empty-command', b'', b':silent read !', body, False),
    ('empty-command-bang', b'', b':silent! read !', body, False),
    ('no-last-command', b'', b':silent read !!', body, False),
    ('no-last-command-bang', b'', b':silent! read !!', body, False),
    ('repeat-last-command', b':silent read !printf "data\\n"\r', b':silent read !!',
     b'first\ndata\ndata\nsecond\nthird\n', False),
    ('temp-read-edit', b'', b':silent read ++edit !printf "data\\n"', inserted, False),
    ('pipe-read-edit', b':set noshelltemp\r', b':silent read ++edit !printf "data\\n"', inserted, False),
    ('global-read', b'', b':g/^first$/silent read !printf "data\\n"', inserted, False),
    ('normal-pipe-read', b':set noshelltemp\r:nmap Q :read !printf data<CR>x\r',
     b':silent normal Q', b'first\nata\nsecond\nthird\n', False),
]

private_output = re.compile(
    r"(E485: Can't read file )/tmp/(?:v[A-Za-z0-9]{6}/0|rust-vim-filter-[A-Za-z0-9]{6}/output)"
)
fields = ('during', 'post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
output = observer.ROOT / 'target/silent-shell-read-pty.json'
output.parent.mkdir(parents=True, exist_ok=True)
results = []


def completed(screen, expected, error):
    if error:
        return any(private_output.search(row) for row in screen['rows'])
    if b'data\n' in expected:
        return any(row.split()[-1:] == ['data'] for row in screen['rows'])
    if b'ata\n' in expected:
        return 'ata' in screen['rows']
    if expected.startswith(b'first\nfirst\n'):
        return screen['rows'][:2] == ['first', 'first']
    return True


for name, setup, command, expected, error in cases:
    case = (name, body, setup, command + b'\r', False)
    def ready(screen):
        if name == 'repeat-last-command':
            return screen['rows'].count('data') == 2
        return completed(screen, expected, error)

    native, rust = [
        observer.observe(case, b'', side, following=[b'j', b'\x0c'], disable_viminfo=True,
                         ready=ready, wait_for_raw=True)
        for side in (True, False)
    ]
    for result in (native, rust):
        assert bytes(result['saved']) == expected and bytes(result['source']) == body, name
        assert result['exit'] == 0 and result['restored'], name
        if name.endswith('-child-stderr'):
            assert bytes(result['raw']).count(b'chatter-stderr') == 1, name
        if error:
            assert sum(bool(private_output.search(row)) for row in result['post']['rows']) == 1, name
    native_post, rust_post = (
        {**result['post'], 'rows': [private_output.sub(r'\1<output>', row)
                                   for row in result['post']['rows']]}
        if error else result['post']
        for result in (native, rust)
    )
    differences = [field for field in fields if field != 'post' and native[field] != rust[field]]
    if native_post != rust_post:
        differences.append('post')
    results.append({'name': name, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps({'vim_version': observer.VERSION, 'observations': results}))
    print(name, differences, flush=True)
assert not any(row['differences'] for row in results)
print(f'Silent shell read: {len(results)} Native/Main PTY pairs matched', flush=True)
