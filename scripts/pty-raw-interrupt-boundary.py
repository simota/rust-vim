#!/usr/bin/env python3
"""未完了回帰: Nativeのui/typebuf先読みがphysical read境界を跨ぐ場合。"""
import importlib.util
import json
from pathlib import Path
SPEC = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
REPORT.OTHER = b'unused\n'
observations = []
for count in [4095, 4096, 8191]:
    case = (str(count), REPORT.TEXT, b':set noro\r', b'x' * count + b'\x03', False)
    native = REPORT.observe(case, b'', True)
    actual = REPORT.observe(case, b'', False)
    expected = REPORT.TEXT if count < 8191 else b'\nnext\nlast\n'
    differences = [key for key in ['saved', 'source', 'exit', 'restored', 'post', 'acknowledged']
                   if native[key] != actual[key]]
    observations.append({'count': count, 'native': native, 'rust': actual, 'differences': differences})
    (REPORT.ROOT / 'target/raw-interrupt-boundary-pty.json').write_text(json.dumps({
        'vim_version': REPORT.VERSION, 'observations': observations}))
    for result in [native, actual]:
        assert bytes(result['saved']) == expected, (count, result['native'], result['saved'])
        assert bytes(result['source']) == REPORT.TEXT
    print(count, differences, flush=True)
assert len(observations) == 3
assert not any(row['differences'] for row in observations)
