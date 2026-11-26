#!/usr/bin/env python3
"""Compare quiet shell commands and ranged filters with the fixed Vim."""
import importlib.util
import json
from pathlib import Path
import re

observer_path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('observer', observer_path)
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
observer.OTHER = b'previous\n'

body = b'first\nsecond\nthird\n'
upper_first = b'FIRST\nsecond\nthird\n'
output = observer.ROOT / 'target/silent-shell-pty.json'
output.parent.mkdir(parents=True, exist_ok=True)
cases = [
    ('shell-output', b'', b':silent !printf \'quiet-\'stdout; printf \'quiet-\'stderr >&2', body),
    ('shell-long-output', b'', b':silent !printf \'quiet-\'stdout; printf \'quiet-\'stderr >&2; '
     b'true; true; true; true; true', body),
    ('shell-status', b'', b':silent !exit 4', body),
    ('shell-status-bang', b'', b':silent! !exit 4', body),
    ('shell-exec', b':set shell=/dev/null/no-shell\r', b':silent !true', body),
    ('shell-copy', b'', b':silent !cat <other> > <other>.copy', body),
    ('shell-filename', b'', b':silent !cat % > <other>.copy', body),
    ('shell-no-history', b'', b':silent !!', body),
    ('shell-no-history-bang', b'', b':silent! !!', body),
    ('shell-history', b':silent !true\r', b':silent !!', body),
    ('shell-no-alternate', b'', b':silent !cat #', body),
    ('shell-no-alternate-bang', b'', b':silent! !cat #', body),
    ('shell-modified', b'ix\x1b', b':silent !true', b'x' + body),
    ('shell-autowrite', b':set autowrite\rix\x1b', b':silent !true', b'x' + body),
    ('shell-autowrite-error', b':set aw fenc=does-not-exist\rix\x1b',
     b':silent !printf \'marker-\'reached', b'x' + body),
    ('shell-autowrite-error-bang', b':set aw fenc=does-not-exist\rix\x1b',
     b':silent! !printf \'marker-\'reached', b'x' + body),
    ('shell-autowrite-error-nowarn', b':set aw nowarn fenc=does-not-exist\rix\x1b',
     b':silent !printf \'marker-\'reached', b'x' + body),
    ('shell-mapping', b':nmap Q :!true<CR>x\r', b':silent normal Q', body[1:]),
    ('shell-mapped-error', b':nmap Q :!!<CR>x\r', b':silent normal Q', body),
    ('shell-mapped-error-bang', b':nmap Q :!!<CR>x\r', b':silent! normal Q', body[1:]),
    ('range-temp', b'', b':silent 1!tr a-z A-Z', upper_first),
    ('range-pipe', b':set noshelltemp\r', b':silent! 1!tr a-z A-Z', upper_first),
    ('range-status', b'', b':silent 1!printf "result\\n"; exit 4', b'result\nsecond\nthird\n'),
    ('range-status-pipe', b':set noshelltemp\r', b':silent! 1!printf "result\\n"; exit 4',
     b'result\nsecond\nthird\n'),
    ('range-readonly', b':set ro\r', b':silent 1!tr a-z A-Z', upper_first),
    ('range-readonly-slow', b':set ro\r', b':silent 1!sleep 0.45; tr a-z A-Z', upper_first),
    ('range-report', b':set report=0\r', b':silent 1,2!tr a-z A-Z', b'FIRST\nSECOND\nthird\n'),
    ('range-reverse', b'', b':silent 3,2!tr a-z A-Z', b'first\nSECOND\nTHIRD\n'),
    ('range-uncaptured', b':set shellredir=>%s\r', b':silent 1!printf \'raw-\'stderr >&2; cat', body),
    ('range-pipe-uncaptured', b':set noshelltemp\r', b':silent 1!printf \'raw-\'stderr >&2; cat', body),
    ('range-pipe-status-uncaptured', b':set noshelltemp\r',
     b':silent! 1!printf "result\\n"; printf \'raw-\'stderr\'\\n\' >&2; exit 4',
     b'result\nsecond\nthird\n'),
    ('range-redirect-uncaptured', b':set shellredir=>\r',
     b':silent 1!printf \'raw-\'stderr >&2; tr a-z A-Z', upper_first),
    ('range-invalid', b'', b':silent 5!true', body),
    ('range-invalid-bang', b'', b':silent! 5!true', body),
    ('range-nomodifiable', b':set noma\r', b':silent 1!cat', body),
    ('range-nomodifiable-bang', b':set noma\r', b':silent! 1!cat', body),
    ('range-mapping', b':nmap Q :1!tr a-z A-Z<CR>x\r', b':silent normal Q',
     b'IRST\nsecond\nthird\n'),
    ('range-exec', b':set shell=/dev/null/no-shell\r', b':silent 1!true', body),
    ('range-exec-bang', b':set shell=/dev/null/no-shell\r', b':silent! 1!true', body),
]
private_output = re.compile(r'/tmp/(?:v[A-Za-z0-9]{6}/1|rust-vim-filter-[A-Za-z0-9]{6}/output)')
fields = ('during', 'post', 'acknowledged', 'following', 'saved', 'source', 'targets', 'exit', 'restored')
results = []


def ready_for(screen, case, saved):
    if case == 'shell-autowrite':
        return not any(screen['rows'])
    if case == 'range-exec-bang':
        return not screen['rows'][-1] and screen['cursor'][1] < 3
    if case in ('range-exec', 'shell-autowrite-error', 'shell-autowrite-error-nowarn'):
        return 'Press ENTER or type command to continue' in screen['rows']
    if case.startswith('range-') and case not in (
        'range-invalid', 'range-invalid-bang', 'range-nomodifiable', 'range-nomodifiable-bang',
        'range-exec', 'range-exec-bang',
    ):
        expected_rows = saved.decode().splitlines()
        return screen['rows'][:len(expected_rows)] == expected_rows and screen['cursor'][1] < 3
    return True


for name, setup, command, saved in cases:
    source = saved if name == 'shell-autowrite' else body
    copied = {'shell-copy': observer.OTHER, 'shell-filename': body}.get(name)
    native, rust = [
        observer.observe((name, body, setup, command + b'\r', False), b'', native,
                         following=[b'j', b'\x0c'], disable_viminfo=True,
                         ready=lambda screen: ready_for(screen, name, saved),
                         cleanup=b':set ma\r' if name.startswith('range-nomodifiable') else b'',
                         target_files=('other', 'other.copy'), expected_source=source,
                         wait_for_raw=True)
        for native in (True, False)
    ]
    for result in (native, rust):
        assert bytes(result['source']) == source and bytes(result['saved']) == saved, name
        assert result['exit'] == 0 and result['restored'], name
        assert result['targets'] == {
            'other': list(observer.OTHER), 'other.copy': None if copied is None else list(copied),
        }, name
        raw = bytes(result['raw'])
        shell_output = name in ('shell-output', 'shell-long-output')
        for stream in (b'quiet-stdout', b'quiet-stderr'):
            assert raw.count(stream) == int(shell_output), (name, stream)
        assert raw.count(b'raw-stderr') == int(name.endswith('-uncaptured')), name
        autowrite_error = name in ('shell-autowrite-error', 'shell-autowrite-error-nowarn')
        assert raw.count(b'[No write since last change]') == int(name == 'shell-autowrite-error'), name
        assert raw.count(b'E213: Cannot convert') == int(autowrite_error), name
        assert raw.count(b'marker-reached') == int(name.startswith('shell-autowrite-error')), name
        assert b'shell returned 4' not in raw, name
        if name == 'range-exec':
            assert sum(bool(private_output.search(row)) for row in result['post']['rows']) == 1, name
    native_post, rust_post = (
        {**result['post'], 'rows': [private_output.sub('<output>', row) for row in result['post']['rows']]}
        if name == 'range-exec' else result['post']
        for result in (native, rust)
    )
    differences = [field for field in fields if field != 'post' and native[field] != rust[field]]
    if native_post != rust_post:
        differences.append('post')
    results.append({'name': name, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps({'vim_version': observer.VERSION, 'observations': results}))
    print(name, differences, flush=True)

assert not any(row['differences'] for row in results)
print(f'Silent shell: {len(results)} Native/Main PTY pairs matched', flush=True)
