#!/usr/bin/env python3
"""filterの末尾/途中置換と行数変化を全画面・独立保存byteで照合する。"""
import importlib.util
import json
import os
from pathlib import Path

spec = importlib.util.spec_from_file_location('report', Path('scripts/pty-global-read-report.py').resolve())
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
original = b'abcdef\nnext\nlast\n'
cases = [
    ('middle-shrink', "1,2!printf 'X\\n'", b'X\nlast\n'),
    ('end-shrink', "2,3!printf 'X\\n'", b'abcdef\nX\n'),
    ('whole-shrink', "%!printf 'X\\n'", b'X\n'),
    ('end-grow', "2,3!printf 'X\\nY\\nZ\\n'", b'abcdef\nX\nY\nZ\n'),
    ('middle-grow', "1,2!printf 'X\\nY\\nZ\\n'", b'X\nY\nZ\nlast\n'),
    ('end-same', "2,3!printf 'X\\nY\\n'", b'abcdef\nX\nY\n'),
    ('async-end', "/./;/./!printf 'X\\n'; : %:~", b'abcdef\nX\n'),
]
output = Path(os.environ.get('RV_FILTER_FOOTER_OBSERVATIONS', 'target/filter-footer-pty.json'))
rows = []
for name, command, expected in cases:
    case = (name, original, b'', (':' + command + '\r').encode(), False)
    def ready(screen):
        return 'X' in screen['rows']
    native = report.observe(case, b'', True, following=[b'\x0c'], ready=ready)
    rust = report.observe(case, b'', False, following=[b'\x0c'], ready=ready)
    fields = ['post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored']
    differences = [key for key in fields if native[key] != rust[key]]
    rows.append({'name': name, 'command': command, 'native': native, 'rust': rust, 'differences': differences})
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(rows))
    for value in [native, rust]:
        assert bytes(value['source']) == original and bytes(value['saved']) == expected
        assert value['exit'] == 0 and value['restored']
    print(name, differences, flush=True)
assert len(rows) == 7 and not any(row['differences'] for row in rows)
