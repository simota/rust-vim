#!/usr/bin/env python3
"""固定Vimとsilent修飾付きeditの保存、修飾の継承、画面を比較する。"""
import importlib.util
import json
import os
import re
from pathlib import Path

observer_path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('observer', observer_path)
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
os.environ['RV_SILENT_EDIT_PATH'] = 'other'

body = b'first\nsecond\nthird\n'
modified = b'x' + body
loaded = b'loaded\nnext\n'
observer.OTHER = loaded
change = b'ix\x1b'
autowrite = b':set awa\r' + change
bad_encoding = b':set awa fenc=does-not-exist\r' + change
duplicate = b':silent !cp %:p:h/other %:p:h/other.copy\r'
cases = [
    ('edit', b'', b':silent edit <other>', loaded),
    ('edit-bang-modifier', b'', b':silent! edit <other>', loaded),
    ('edit-new', b'', b':silent edit <other>.new', b''),
    ('edit-reload', change, b':silent edit!', body),
    ('edit-force', change, b':silent edit! <other>', loaded),
    ('edit-refused', change, b':silent edit <other>|set number', modified),
    ('edit-refused-bang', change, b':silent! edit <other>|set number', modified),
    ('edit-then-print', b'', b':silent edit <other>|1p', loaded),
    ('edit-keep-print', b'', b':1p|silent edit <other>', loaded),
    ('edit-line', b'', b':silent edit +2 <other>', loaded),
    ('edit-mapping', b':nmap Q :edit %:p:h/other<CR>x\r', b':silent normal Q', loaded[1:]),
    ('plus-print', b'', b':silent edit +1p <other>', loaded),
    ('plus-error', b'', b':silent edit +nosuch <other>|set number', loaded),
    ('plus-error-bang', b'', b':silent! edit +nosuch <other>|set number', loaded),
    ('edit-dir', b'', b':silent edit %:p:h', b''),
    ('edit-dir-bang', b'', b':silent! edit %:p:h|set number', b''),
    ('edit-bad-parent', b'', b':silent edit <other>/child', b''),
    ('edit-bad-parent-bang', b'', b':silent! edit <other>/child|set number', b''),
    ('edit-alt', b'', b':silent edit #', body),
    ('edit-alt-bang', b'', b':silent! edit #|set number', body),
    ('edit-autowrite', autowrite, b':silent edit <other>', loaded),
    ('edit-autowrite-bang', autowrite, b':silent! edit <other>', loaded),
    ('edit-save-error', bad_encoding, b':silent edit <other>|set number', modified),
    ('edit-save-error-bang', bad_encoding, b':silent! edit <other>|set number', modified),
    ('edit-wildcard', b'', b':silent edit <other>*', loaded),
    ('edit-long', b'', b':silent edit ' + b' ' * 78 + b'<other>', loaded),
    ('wildcard-none', b'', b':silent edit <other>.absent*', b''),
    ('wildcard-many', duplicate, b':silent edit <other>*|set number', body),
    ('wildcard-many-bang', duplicate, b':silent! edit <other>*|set number', body),
    ('plus-file-read', b'', rb':silent edit +read\ %:p:h/other <other>|set number',
     b'loaded\nloaded\nnext\nnext\n'),
    ('plus-file-read-alone', b'', rb':silent edit +read\ %:p:h/other <other>',
     b'loaded\nloaded\nnext\nnext\n'),
    ('plus-file-error', b'', rb':silent edit +read\ %:p:h/other.missing <other>|set number',
     loaded),
    ('plus-file-read-bang', b'', rb':silent! edit +read\ %:p:h/other.missing <other>|set number',
     loaded),
    ('edit-previous-and-tail', b'', b':1p|silent edit <other>|2p', loaded),
    ('edit-previous-and-plus', b'', b':1p|silent edit +2 <other>|2p', loaded),
    ('edit-previous-and-autowrite', autowrite, b':1p|silent edit <other>|2p', loaded),
    ('edit-env', b'', b':silent edit %:p:h/$RV_SILENT_EDIT_PATH', loaded),
]
numbered = {
    'edit-refused-bang', 'plus-error', 'plus-error-bang', 'edit-dir-bang',
    'edit-bad-parent-bang', 'edit-alt-bang', 'edit-save-error-bang',
    'wildcard-many-bang', 'plus-file-read', 'plus-file-read-bang',
}
footer_errors = {
    'edit-refused': 'E37: No write since last change (add ! to override)',
    'edit-alt': "E194: No alternate file name to substitute for '#'",
    'plus-error': 'E492: Not an editor command: nosuch',
    'wildcard-many': 'E77: Too many file names',
}
prompt = 'Press ENTER or type command to continue'
confirm = {
    'edit-save-error', 'plus-file-error', 'edit-previous-and-tail',
    'edit-previous-and-plus', 'edit-previous-and-autowrite',
}
fields = ('during', 'post', 'acknowledged', 'following', 'saved', 'source', 'targets', 'exit', 'restored')
output = observer.ROOT / 'target/silent-edit-pty.json'
output.parent.mkdir(parents=True, exist_ok=True)
results = []


def ready_for(screen, name, saved):
    rows = screen['rows']
    if name in footer_errors:
        return rows[-1] == footer_errors[name]
    if name in confirm:
        return prompt in rows
    expected = saved.decode().splitlines() or ['']
    if name in numbered:
        return (has_first_line_number(rows[0])
                and [re.sub(r'^ *\d+(?: |$)', '', row) for row in rows[:len(expected)]] == expected)
    return rows[:len(expected)] == expected and screen['cursor'][1] < len(expected)


def has_first_line_number(row):
    return row == '  1' or row.startswith('  1 ')


for name, setup, command, saved in cases:
    source = modified if setup == autowrite else body
    native, rust = [
        observer.observe((name, body, setup, command + b'\r', False), b'', is_native,
                         following=[b'j', b'\x0c'], disable_viminfo=True,
                         target_files=('other', 'other.copy'), expected_source=source,
                         ready=lambda screen: ready_for(screen, name, saved))
        for is_native in (True, False)
    ]
    for result in (native, rust):
        assert bytes(result['saved']) == saved and bytes(result['source']) == source, name
        assert result['exit'] == 0 and result['restored'], name
        assert result['targets'] == {
            'other': list(loaded), 'other.copy': list(loaded) if setup == duplicate else None,
        }, name
        footer = result['post']['rows']
        if name == 'edit-save-error':
            assert any('E213: Cannot convert' in row for row in footer), name
            assert 'E37: No write since last change (add ! to override)' in footer, name
        if name in numbered:
            assert has_first_line_number(footer[0]), name
        if name == 'plus-file-error':
            assert "E484: Can't open file <root>/other.missing" in footer, name
            assert has_first_line_number(result['acknowledged']['rows'][0]), name
        if name in footer_errors:
            assert footer[-1] == footer_errors[name], name
        assert (prompt in footer) == (name in confirm), name
    differences = [field for field in fields if native[field] != rust[field]]
    results.append({'name': name, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps({'vim_version': observer.VERSION, 'observations': results}))
    print(name, differences, flush=True)

assert not any(row['differences'] for row in results)
print(f'Silent edit: {len(results)} Native/Main PTY pairs matched', flush=True)
