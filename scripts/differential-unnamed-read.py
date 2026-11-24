#!/usr/bin/env python3
"""Compare filename adoption and subsequent writes after reading into a buffer."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

from differential import vim_state


SETTINGS = ('', 'cpo+=f', 'cpo-=a cpo+=f', 'cpo-=a')
COMMANDS = (
    'read {other}', '0read {other}', 'read ++edit {other}', 'read {missing}',
    'read {directory}', 'read {prior}', 'silent read !printf x',
    'read {other}\r:write', 'read {other}\r:write!',
)
CASES = [(True, flag, command) for flag in SETTINGS for command in COMMANDS]
CASES.extend((False, flag, command)
             for flag in ('cpo+=f', 'cpo-=a cpo+=f')
             for command in ('read {other}', 'read {missing}'))
MARKS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.'`\x22<>"
ORIGINAL = 'original\nlast'
READABLE = b'incoming\nrest\n'
output = Path(os.environ.get('RV_UNNAMED_READ_OBSERVATIONS', 'target/unnamed-read.json'))
output.parent.mkdir(parents=True, exist_ok=True)
rows = []
for unnamed, flag, command in CASES:
    with tempfile.TemporaryDirectory(prefix='rv-name-read-') as directory:
        root = Path(directory)
        paths = {'prior': root / 'vim-input', 'other': root / 'readable',
                 'directory': root / 'dir', 'missing': root / 'missing'}
        paths['directory'].mkdir()
        paths['other'].write_bytes(READABLE)
        keys = 'mA' + (':enew\r' if unnamed else '')
        if flag:
            keys += ':set ' + flag + '\r'
        keys += ':' + command.format_map(paths) + '\r'
        native = vim_state(ORIGINAL, keys, root, observed_registers='.:/%#', observed_marks=MARKS)
        native_files = {key: list(path.read_bytes()) for key, path in paths.items() if path.is_file()}
        paths['prior'].write_bytes((ORIGINAL + '\n').encode())
        paths['other'].write_bytes(READABLE)
        paths['missing'].unlink(missing_ok=True)
        key_file = root / 'keys'
        key_file.write_text(keys)
        rust = json.loads(subprocess.check_output(
            ['target/debug/examples/ex-driver', str(paths['prior']), str(key_file)],
            text=True, timeout=10))
        rust_files = {key: list(path.read_bytes()) for key, path in paths.items() if path.is_file()}
    differences = sorted(key for key in native.keys() | rust.keys() if native.get(key) != rust.get(key))
    if native_files != rust_files:
        differences.append('files')
    rows.append({'unnamed': unnamed, 'setting': flag, 'command': command,
                 'native': native, 'rust': rust,
                 'native_files': native_files, 'rust_files': rust_files, 'differences': differences})
    print(unnamed, flag, repr(command), differences, flush=True)
output.write_text(json.dumps(rows, ensure_ascii=False))
assert len(rows) == len(CASES) and not any(row['differences'] for row in rows)
