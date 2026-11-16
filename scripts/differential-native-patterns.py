#!/usr/bin/env python3
"""固定Native32条件のpattern元byte・範囲・captureをRustのByteText入口へ照合する。"""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

output = Path(os.environ.get('RV_NATIVE_PATTERN_DIFFERENTIAL', 'target/native-pattern-differential.json'))
output.parent.mkdir(parents=True, exist_ok=True)
native_output = output.with_suffix('.native.json')
subprocess.run([sys.executable, 'scripts/collect-native-patterns.py'],
               env={**os.environ, 'RV_NATIVE_PATTERN_OBSERVATIONS': str(native_output)}, check=True)
native = json.loads(native_output.read_text())
assert len(native['rows']) == 32
driver = Path('target/debug/examples/byte-regex-driver').resolve()
sha = hashlib.sha256(driver.read_bytes()).hexdigest()
cases = [{'bytes': row['text'], 'pattern_bytes': row['pattern'], 'start': 0, 'string_mode': True}
         for row in native['rows']]
with tempfile.TemporaryDirectory(prefix='rust-vim-native-pattern-driver-') as temporary:
    program = Path(temporary) / 'cases.json'
    program.write_text(json.dumps(cases))
    result = subprocess.run([str(driver), str(program)], capture_output=True, text=True, timeout=30)
    assert result.returncode == 0, result.stderr
actual = json.loads(result.stdout)
assert len(actual) == len(cases)
rows = []
for row, rust in zip(native['rows'], actual):
    match = row['native']
    expected = {'error': False, 'range': None if match['start'] < 0 else [match['start'], match['end']],
                'bytes': match['bytes']}
    rows.append({'name': row['name'], 'pattern': row['pattern'], 'text': row['text'],
                 'native': expected, 'rust': rust,
                 'differences': [] if rust == expected else ['result']})
    print(row['name'], rows[-1]['differences'], flush=True)
output.write_text(json.dumps({'driver_sha': sha, 'reference_sha': native['reference_sha'], 'rows': rows}))
assert not any(row['differences'] for row in rows)
assert hashlib.sha256(driver.read_bytes()).hexdigest() == sha
