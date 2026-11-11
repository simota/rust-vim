#!/usr/bin/env python3
"""文字キー右辺の簡約と非再マップ時のInsertをNative実PTYへ比較する。"""
import sys
sys.dont_write_bytecode = True
import importlib.util
import json
import os
from pathlib import Path

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_CHARACTER_RHS_OBSERVATIONS', 'target/character-mapping-rhs-pty.json'))
observations = []
for name in ['C-h', 'C-l']:
    for command in ['imap', 'inoremap']:
        for star in ['', '*']:
            label = command + '-' + star + name
            prelude = (':set noro\r:' + command + ' Q <' + star + name + '>\r').encode()
            case = (label, report.TEXT, prelude, b'iXQ\x1b', False)
            native = report.observe(case, b'', True)
            rust = report.observe(case, b'', False)
            expected = (b'X\x0c' if name == 'C-l' else b'') + report.TEXT
            differences = [key for key in ['saved', 'source', 'exit', 'restored', 'post', 'acknowledged']
                           if native[key] != rust[key]]
            observations.append({'label': label, 'expected': list(expected),
                                 'native': native, 'rust': rust, 'differences': differences})
            output.write_text(json.dumps({'vim_version': report.VERSION, 'observations': observations}))
            for result in [native, rust]:
                assert bytes(result['saved']) == expected
                assert bytes(result['source']) == report.TEXT
                assert result['exit'] == 0 and result['restored']
            assert not differences, (label, differences)
            print(label, 'frame/cursor/save/TTY matched', flush=True)
assert len(observations) == 8
