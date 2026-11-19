#!/usr/bin/env python3
"""ファイルから読む Ex の silent 修飾を固定 Vim の実端末と比較する。"""
import importlib.util
import json
from pathlib import Path

observer_path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('observer', observer_path)
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
observer.OTHER = b'inserted\nsecond insertion\n'
body = b'first\nsecond\nthird\n'
inserted = b'first\n' + observer.OTHER + b'second\nthird\n'
repeated = b'first\n' + body + b'second\nthird\n'

cases = [
    ('ordinary', b'', b':1read <other>', inserted),
    ('silent-read', b'', b':silent 1read <other>', inserted),
    ('silent-bang-read', b'', b':silent! 1read <other>', inserted),
    ('silent-read-tail', b'', b':silent 1read <other>|set number', inserted),
    ('silent-read-missing', b'', b':silent read <other>.missing|set number', body),
    ('silent-bang-read-missing', b'', b':silent! read <other>.missing|set number', body),
    ('readonly', b':set ro\r', b':silent 1read <other>', inserted),
    ('nomodifiable-error', b':set noma\r', b':silent 1read <other>|set number', body),
    ('nomodifiable-bang', b':set noma\r', b':silent! 1read <other>|set number', body),
    ('range-error', b'', b':silent 9read <other>|set number', body),
    ('range-bang', b'', b':silent! 9read <other>|set number', body),
    ('option-error', b'', b':silent read ++unknown <other>|set number', body),
    ('option-bang', b'', b':silent! read ++unknown <other>|set number', body),
    ('global', b'', b':global/^first$/silent read <other>', inserted),
    ('prior-print', b'', b':1p|silent 1read <other>|set number', inserted),
    ('prior-print-with-tail', b'', b':1p|silent 1read <other>|2p', inserted),
    ('prior-print-missing', b'', b':1p|silent read <other>.missing|2p', body),
    ('prior-print-bang-missing', b'', b':1p|silent! read <other>.missing|2p', body),
    ('read-current', b'', b':silent read', repeated),
    ('read-edit', b'', b':silent 1read ++edit <other>', inserted),
    ('filename-modifier', b'', b':silent 1read %:p:h/other', inserted),
    ('glob-read', b'', b':silent 1read <other>*', inserted),
    ('glob-missing', b'', b':silent! 1read <other>.*|set number', body),
    ('generated-silent', b':nmap Q :read /dev/null<CR>\r', b':silent normal Q', body),
    ('normal-read-current', b':nmap Q :read<CR>\r', b':silent normal Q', repeated),
    ('normal-bang-read-missing', b':nmap Q :read /dev/null/missing<Bar>set number<CR>\r',
     b':silent! normal Q', body),
    ('later-print-glob', b'', b':1p|silent 1read <other>*|2p', inserted),
    ('only-prior-print', b'', b':1p|silent 1read <other>', inserted),
    ('prior-multiline', b'', b':1,2p|silent 1read <other>', inserted),
    ('prior-print-glob-missing', b'', b':1p|silent! read <other>.*|2p', body),
    ('missing-bang-no-tail', b'', b':silent! read <other>.missing', body),
    ('generated-missing-nested', b':nmap Q :read /dev/null/missing<CR>\r',
     b':silent normal Q', body),
    ('missing-with-quoted-byte', b'', b':silent read /dev/null/missing-\x16\xff', body),
    ('missing-long', b'', b':silent read ' + b' ' * 45 + b'<other>.missing', body),
    ('read-long', b'', b':silent read ' + b' ' * 75 + b'<other>', inserted),
    ('nomodifiable-after-print', b':set noma\r', b':1p|silent! 1read <other>|2p', body),
    ('directory', b'', b':silent read /tmp|set number', body),
    ('directory-bang', b'', b':silent! read /tmp|set number', body),
    ('two-silent-reads', b'', b':1p|silent 1read <other>|silent $read <other>|2p',
     inserted + observer.OTHER),
    ('read-at-zero', b'', b':silent 0read <other>', observer.OTHER + body),
    ('read-at-end', b'', b':silent $read <other>', body + observer.OTHER),
    ('read-reversed', b'', b':silent 3,1read <other>', body + observer.OTHER),
    ('read-reversed-bang', b'', b':silent! 3,1read <other>', body + observer.OTHER),
    ('read-empty', b'', b':silent read <other>', body),
]

prompts = {
    'prior-print-with-tail', 'prior-print-missing', 'prior-print-bang-missing',
    'later-print-glob', 'prior-multiline', 'prior-print-glob-missing',
    'missing-long', 'two-silent-reads',
}
numbered = {
    'silent-read-tail', 'silent-bang-read-missing', 'glob-missing',
    'normal-bang-read-missing', 'directory-bang', 'prior-print',
}


def ready_for(name, expected):
    if name in prompts:
        return lambda screen: screen['rows'][-1] == 'Press ENTER or type command to continue'
    if name in numbered:
        return lambda screen: screen['rows'][0] == '  1 first'
    if expected == inserted:
        return lambda screen: screen['rows'][2] == 'second insertion'
    if expected == repeated:
        return lambda screen: screen['rows'][1] == 'first'
    if name == 'read-at-zero':
        return lambda screen: screen['rows'][0] == 'inserted'
    if name in {'read-at-end', 'read-reversed', 'read-reversed-bang'}:
        return lambda screen: screen['rows'][3] == 'inserted'
    if name == 'read-empty':
        return lambda screen: screen['cursor'][1] == 1
    return None


output = observer.ROOT / 'target/silent-read-pty.json'
output.parent.mkdir(parents=True, exist_ok=True)
fields = ('during', 'post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
results = []
read_source = observer.OTHER
for name, prelude, command, expected in cases:
    observer.OTHER = b'' if name == 'read-empty' else read_source
    case = (name, body, prelude, command + b'\r', False)
    native, rust = [
        observer.observe(case, b'', side, following=[b'j', b'\x0c'], disable_viminfo=True,
                         ready=ready_for(name, expected))
        for side in (True, False)
    ]
    differences = [field for field in fields if native[field] != rust[field]]
    results.append({'name': name, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps({'vim_version': observer.VERSION, 'observations': results}))
    for result in (native, rust):
        assert bytes(result['saved']) == expected and bytes(result['source']) == body, name
        assert result['exit'] == 0 and result['restored'], name
    print(name, differences, flush=True)
assert not any(row['differences'] for row in results)
print(f'Silent read: {len(results)} Native/Main PTY pairs matched', flush=True)
