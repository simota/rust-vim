#!/usr/bin/env python3
"""固定Vimとsilent修飾付きglobalの編集・履歴・画面を比較する。"""
import importlib.util
import json
import re
from pathlib import Path

observer_path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('observer', observer_path)
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
observer.OTHER = b'prior\n'

body = b'first\nsecond\nthird\n'
cases = [
    ('print', b'', b':silent g/i/p', body),
    ('default-print', b'', b':silent g/i/', body),
    ('delete', b'', b':silent g/i/d', b'second\n'),
    ('delete-readonly', b':set ro\r', b':silent g/i/d', b'second\n'),
    ('delete-reverse', b'', b':silent v/i/d', b'first\nthird\n'),
    ('no-match', b'', b':silent g/absent/p', body),
    ('no-match-bang', b'', b':silent! g/absent/p', body),
    ('sub-no-match', b'', b':silent g/i/s/absent/x/', body),
    ('sub-no-match-bang', b'', b':silent! g/i/s/absent/x/', body),
    ('mapped', b':nmap Q :g/i/d<CR>iX<Esc>\r', b':silent normal Q', b'Xsecond\n'),
    ('nested-print', b'', b':silent g/i/g/i/p', body),
    ('nested-print-only', b'', b':g/i/silent g/i/p', body),
    ('leading-print', b'', b':1p|silent g/i/p', body),
    ('leading-delete', b'', b':1p|silent g/i/d', b'second\n'),
    ('leading-count', b':set report=0\r', b':1p|silent g/i/d', b'second\n'),
    ('sub-count', b':set report=0\r', b':silent g/i/s/i/I/', b'fIrst\nsecond\nthIrd\n'),
    ('range-reverse', b'', b':silent 3,1g/i/d', b'second\n'),
    ('unknown', b'', b':silent g/i/nosuch | d', body),
    ('unknown-bang', b'', b':silent! g/i/nosuch | d', body),
    ('after-error', b'', b':silent g/i/d | nosuch', b'second\nthird\n'),
    ('after-error-bang', b'', b':silent! g/i/d | nosuch', b'second\n'),
    ('unknown-mapped', b':nmap Q :silent g/i/nosuch<CR>iX<Esc>\r', b':normal Q', body),
    ('unknown-bang-mapped', b':nmap Q :silent! g/i/nosuch<CR>iX<Esc>\r',
     b':normal Q', b'first\nsecond\nXthird\n'),
    ('async-read', b'', b':silent g/i/r!printf added', b'first\nadded\nsecond\nthird\nadded\n'),
    ('async-read-error', b':set shell=/dev/null/no-shell\r', b':silent g/i/r!true', body),
    ('async-read-error-bang', b':set shell=/dev/null/no-shell\r', b':silent! g/i/r!true', body),
    ('previous-missing', b'', b':silent g//d', body),
    ('previous-missing-bang', b'', b':silent! g//d', body),
    ('vglobal-bang', b'', b':silent! v!/i/d', body),
    ('nested-restricted', b'', b':silent g/i/1g/i/d', body),
    ('nested-restricted-bang', b'', b':silent! g/i/1g/i/d', body),
    ('missing-delimiter', b'', b':silent g', body),
    ('letter-delimiter', b'', b':silent g abc', body),
    ('bad-backslash', b'', rb':silent g\q', body),
    ('bad-regex', b'', rb':silent g/\(/d', body),
    ('bad-regex-bang', b'', rb':silent! g/\(/d', body),
    ('explicit-v-bang', b'', b':silent v!/i/d', body),
    ('invalid-address', b'', b':silent 5g/i/d', body),
    ('invalid-address-bang', b'', b':silent! 5g/i/d', body),
    ('nested-silent-delete', b':set report=0\r', b':g/i/silent g/i/d', b'second\n'),
    ('normal-delete', b'', b':silent g/i/normal dd', b'second\n'),
    ('leading-error', b'', b':1p|silent g/i/nosuch', body),
    ('async-file-error', b'', b':silent g/i/r <other>.missing', body),
    ('async-file-error-bang', b'', b':silent! g/i/r <other>.missing', body),
    ('async-file-print', b'', b':silent g/i/r <other> | p', b'first\nprior\nsecond\nthird\nprior\n'),
]
prompt = 'Press ENTER or type command to continue'
errors = {
    'unknown': 'E492: Not an editor command: nosuch | d',
    'after-error': 'E492: Not an editor command: nosuch',
    'unknown-mapped': 'E492: Not an editor command: nosuch',
    'async-read-error': "E485: Can't read file ",
    'previous-missing': 'E35: No previous regular expression',
    'nested-restricted': 'E147: Cannot do :global recursive with a range',
    'bad-regex': r'E54: Unmatched \(',
    'leading-error': 'E492: Not an editor command: nosuch',
    'async-file-error': "E484: Can't open file ",
}
footer_errors = {
    'missing-delimiter': 'E148: Regular expression missing from :global',
    'letter-delimiter': "E146: Regular expressions can't be delimited by letters",
    'bad-backslash': r'E10: \ should be followed by /, ? or &',
    'explicit-v-bang': 'E477: No ! allowed',
    'invalid-address': 'E16: Invalid range',
}
private_output = re.compile(r'/tmp/(?:v[A-Za-z0-9]{6}/0|rust-vim-filter-[A-Za-z0-9]{6}/output)')
fields = ('during', 'post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
output = observer.ROOT / 'target/silent-global-pty.json'
output.parent.mkdir(parents=True, exist_ok=True)
results = []


def ready_for(screen, name, saved):
    if name in errors:
        return prompt in screen['rows']
    expected = saved.decode().splitlines()
    return screen['rows'][:len(expected)] == expected and screen['cursor'][1] < len(expected)


for name, setup, command, saved in cases:
    native, rust = [
        observer.observe((name, body, setup, command + b'\r', False), b'', native,
                         following=[b'j', b'\x0c'], disable_viminfo=True,
                         ready=lambda screen: ready_for(screen, name, saved))
        for native in (True, False)
    ]
    for result in (native, rust):
        assert bytes(result['saved']) == saved and bytes(result['source']) == body, name
        assert result['exit'] == 0 and result['restored'], name
        post = result['post']['rows']
        assert (prompt in post) == (name in errors), name
        if name in errors:
            assert any(row.startswith(errors[name]) for row in post), name
        if name in footer_errors:
            assert post[-1] == footer_errors[name], name
        if name in ('previous-missing', 'bad-regex'):
            assert 'E476: Invalid command' in post, name
        if name == 'async-read-error':
            assert sum(bool(private_output.search(row)) for row in post) == 1, name
    native_post, rust_post = (
        {**result['post'], 'rows': [private_output.sub('<output>', row) for row in result['post']['rows']]}
        if name == 'async-read-error' else result['post']
        for result in (native, rust)
    )
    differences = [field for field in fields if field != 'post' and native[field] != rust[field]]
    if native_post != rust_post:
        differences.append('post')
    results.append({'name': name, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps({'vim_version': observer.VERSION, 'observations': results}))
    print(name, differences, flush=True)

assert not any(row['differences'] for row in results)
print(f'Silent global: {len(results)} Native/Main PTY pairs matched', flush=True)
