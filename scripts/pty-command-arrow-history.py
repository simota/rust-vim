#!/usr/bin/env python3
"""未完了回帰: コマンド行のUpによる履歴呼出しとDownによる元入力復帰。"""
import importlib.util
import json
from pathlib import Path

SPEC = importlib.util.spec_from_file_location('read_report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
REPORT.OTHER = b'unused\n'
case = ('command-history', REPORT.TEXT, b":set noro\r:echo 'old'\r:echo 'new'\r", b':', False)
following = [b'\x1bOA', b'\x1bOB', b'\x1b', b'\x0c']
native = REPORT.observe(case, b'', True, following=following)
actual = REPORT.observe(case, b'', False, following=following)
differences = [key for key in ['saved', 'source', 'exit', 'restored', 'post', 'acknowledged']
               if native[key] != actual[key]]
for index, (n, a) in enumerate(zip(native['following'], actual['following'])):
    if n['screen'] != a['screen']:
        differences.append(f'following.{index}')
(REPORT.ROOT / 'target/command-arrow-history-pty.json').write_text(json.dumps({
    'vim_version': REPORT.VERSION, 'native': native, 'rust': actual, 'differences': differences}))
for result in [native, actual]:
    assert bytes(result['saved']) == REPORT.TEXT and bytes(result['source']) == REPORT.TEXT
assert native['following'][0]['screen']['rows'][-1] == ":echo 'new'"
assert native['following'][1]['screen']['rows'][-1] == ':'
print(differences, flush=True)
assert not differences
