#!/usr/bin/env python3
"""nomoreの範囲print/global print/readの全phaseと保存を比較する。"""
import importlib.util
import json
import os
from pathlib import Path
import sys
sys.dont_write_bytecode = True
path = Path('scripts/pty-global-read-report.py').resolve()
spec = importlib.util.spec_from_file_location('report', path)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'added\n'
original = b''.join(f'a{i:02}\n'.encode() for i in range(30))
output = Path(os.environ.get('RV_NOMORE_OUTPUT_OBSERVATIONS', 'target/nomore-output-pty.json'))
rows = []
read_expected = b''.join(f'a{i:02}\n'.encode() + report.OTHER for i in range(30))
cases = [
    ('range', b':%p\r', original, False),
    ('global', b':g/^a/p\r', original, False),
    ('read', b':g/^a/r <other>\r', read_expected, False),
    ('readonly-read', b':g/^a/r <other>\r', read_expected, True),
]
for name, command, expected, readonly in cases:
    for response in [b'\r', b'k', b'\x1b[A', b'dd', b'\x04']:
        prelude = b':set nomore ro report=0\r' if readonly else b':set nomore noro report=0\r'
        case = ('nomore-' + name, original, prelude, command, readonly)
        ready = lambda screen: 'Press ENTER' in screen['rows'][-1]
        native = report.observe(case, b'', True, following=[b'\x0c'], ready=ready, acknowledgement=response)
        rust = report.observe(case, b'', False, following=[b'\x0c'], ready=ready, acknowledgement=response)
        differences = [k for k in ['saved', 'source', 'exit', 'restored', 'post', 'acknowledged', 'following'] if native[k] != rust[k]]
        rows.append({'name': name, 'response': list(response), 'native': native, 'rust': rust, 'differences': differences})
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text(json.dumps(rows))
        wanted = b''.join(expected.splitlines(keepends=True)[:-1]) if response == b'dd' else expected
        for value in [native, rust]:
            assert bytes(value['saved']) == wanted and bytes(value['source']) == original
            assert value['exit'] == 0 and value['restored']
        print(name, list(response), differences, flush=True)
assert len(rows) == 20
assert not any(x['differences'] for x in rows)
