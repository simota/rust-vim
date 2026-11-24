#!/usr/bin/env python3
"""Compare file marks after a new buffer takes the name of a former buffer."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

from differential import vim_state


BODY = 'long first line\n  second\nlast words'
FILE_MARKS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'
AFTER = (
    '', "'A", '`A', "d'A", 'd`A', ":'Aprint\r", 'ggOnew\x1b', 'ggOnew\x1bu',
    'ggOnew\x1bu\x12', 'dd', ':edit\r', 'ggmA', 'G$ma',
)
output = Path(os.environ.get('RV_ADOPTED_MARK_OBSERVATIONS', 'target/adopted-file-marks.json'))
output.parent.mkdir(parents=True, exist_ok=True)
rows = []
for adopt in ('write', 'read'):
    for mark in ('G$mA', 'gg$mA'):
        for after in AFTER:
            with tempfile.TemporaryDirectory(prefix='rv-adopted-mark-') as directory:
                root = Path(directory)
                source = root / 'vim-input'
                command = f':write! {source}\r' if adopt == 'write' else f':set cpo+=f\r:read {source}\r'
                keys = mark + ':enew\riX\n Y\x1b' + command + 'gg0' + after
                native = vim_state(BODY, keys, root, observed_registers='.:/%#', observed_marks=FILE_MARKS)
                native_bytes = list(source.read_bytes())
                source.write_text(BODY + '\n')
                key_file = root / 'keys'
                key_file.write_text(keys)
                rust = json.loads(subprocess.check_output(
                    ['target/debug/examples/ex-driver', str(source), str(key_file)], text=True, timeout=10))
                rust_bytes = list(source.read_bytes())
            differences = [key for key in ('text', 'cursor', 'registers') if native[key] != rust[key]]
            if any(native['marks'][mark] != rust['marks'][mark] for mark in FILE_MARKS):
                differences.append('file_marks')
            if native_bytes != rust_bytes:
                differences.append('source_bytes')
            rows.append({'adopt': adopt, 'mark': mark, 'after': after, 'native': native, 'rust': rust,
                         'native_bytes': native_bytes, 'rust_bytes': rust_bytes, 'differences': differences})
            print(adopt, mark, repr(after), differences, flush=True)
output.write_text(json.dumps(rows, ensure_ascii=False))
assert len(rows) == 2 * 2 * len(AFTER) and not any(row['differences'] for row in rows)
