#!/usr/bin/env python3
"""Moreと末尾ACKの矢印/Pageキーを全画面・独立保存で比較する。"""
import importlib.util
import json
import os
from pathlib import Path
import sys
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('report', Path('scripts/pty-global-read-report.py').resolve())
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
original = b'abcdef\n' + b''.join(f'L{i:02}\n'.encode() for i in range(1, 60))
output = Path(os.environ.get('RV_MORE_NAVIGATION_OBSERVATIONS', 'target/more-navigation-pty.json'))
rows = []
for phase in ['pending', 'complete']:
    for name, key in [('up', b'\x1b[A'), ('down', b'\x1b[B'), ('pageup', b'\x1b[5~'), ('pagedown', b'\x1b[6~')]:
        case = (phase + '-' + name, original, b':set more noro\r', b':%p\r', False)
        steps = [b'G'] if phase == 'complete' else ([b' '] if name in ['up', 'pageup'] else [])
        def finish(screen):
            return b'q' if '-- More --' in screen['rows'][-1] else (b'\r' if 'Press ENTER' in screen['rows'][-1] else b'')
        steps += [key, finish, b'\x0c']
        native = report.observe(case, b'', True, following=steps, ready=lambda screen: '-- More --' in screen['rows'][-1])
        rust = report.observe(case, b'', False, following=steps, ready=lambda screen: '-- More --' in screen['rows'][-1])
        differences = [k for k in ['saved', 'source', 'exit', 'restored', 'post', 'acknowledged', 'following'] if native[k] != rust[k]]
        rows.append({'phase': phase, 'key': name, 'native': native, 'rust': rust, 'differences': differences})
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text(json.dumps(rows))
        for value in [native, rust]:
            assert bytes(value['saved']) == original and bytes(value['source']) == original
            assert value['exit'] == 0 and value['restored']
        print(phase, name, differences, flush=True)
assert len(rows) == 8
assert not any(row['differences'] for row in rows)
