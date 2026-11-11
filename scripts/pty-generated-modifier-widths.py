#!/usr/bin/env python3
"""簡約されない生成Control文字の挿入幅と次のphysical read境界を比較する。"""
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
output = Path(os.environ.get('RV_GENERATED_MODIFIER_OBSERVATIONS', 'target/generated-modifier-widths-pty.json'))
observations = []
for count, deleted in [(1, 61), (15, 54), (20, 71), (60, 71)]:
    original = b'a' * 10000 + b'\nnext\nlast\n'
    prelude = b':set noro\r:nmap Q ' + b'<*C-->' * count + b'\rQ\x0c'
    case = ('control-minus-' + str(count), original, prelude, b'x' * 4176 + b'\x03', False)
    native = report.observe(case, b'', True, startup_ready=lambda s: s['rows'][0] == 'a' * 80)
    rust = report.observe(case, b'', False, startup_ready=lambda s: s['rows'][0] == 'a' * 80)
    differences = [key for key in ['saved', 'source', 'exit', 'restored', 'post', 'acknowledged']
                   if native[key] != rust[key]]
    observations.append({'count': count, 'deleted': deleted, 'prelude': list(prelude),
                         'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps({'vim_version': report.VERSION, 'observations': observations}))
    for result in [native, rust]:
        assert bytes(result['saved']) == b'a' * (10000 - deleted) + b'\nnext\nlast\n'
        assert bytes(result['source']) == original
        assert result['exit'] == 0 and result['restored']
    assert not differences, (count, differences)
    print(count, 'generated modifier width/frame/save/TTY matched', flush=True)
assert len(observations) == 4
