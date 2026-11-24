#!/usr/bin/env python3
"""Compare filename and mark state around writes from an unnamed buffer."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

from differential import vim_state


SETTINGS = ('', 'cpo-=F', 'cpo+=P', 'cpo-=F cpo+=P', 'cpo-=A', 'cpo-=A cpo+=P')
COMMANDS = (
    'write {new}', '2write {new}', 'write >> {existing}', '2write >> {existing}',
    'write {bad}', 'write {existing}', 'write! {prior}', 'write >> {new}',
    'write! >> {new}', '2write {existing}', 'write! {existing}',
)
MARKS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.'`\x22<>"
ORIGINAL = b'original\n'
EXISTING = b'existing\n'
output = Path(os.environ.get('RV_UNNAMED_WRITE_OBSERVATIONS', 'target/unnamed-write.json'))
output.parent.mkdir(parents=True, exist_ok=True)
rows = []
for setting in SETTINGS:
    for write in COMMANDS:
        with tempfile.TemporaryDirectory(prefix='rv-name-write-') as directory:
            root = Path(directory)
            paths = {name: root / name for name in ('new', 'existing')}
            paths['prior'] = root / 'vim-input'
            paths['bad'] = root / 'missing' / 'file'
            paths['existing'].write_bytes(EXISTING)
            keys = 'mA:enew\ri' + 'one\ntwo\nthree' + '\x1b'
            if setting:
                keys += ':set ' + setting + '\r'
            keys += ':' + write.format_map(paths) + '\r'
            native = vim_state(ORIGINAL.decode().rstrip('\n'), keys, root,
                               observed_registers='.:/%#', observed_marks=MARKS)
            native_files = {key: list(path.read_bytes()) for key, path in paths.items() if path.is_file()}
            paths['prior'].write_bytes(ORIGINAL)
            paths['existing'].write_bytes(EXISTING)
            paths['new'].unlink(missing_ok=True)
            key_file = root / 'keys'
            key_file.write_text(keys)
            rust = json.loads(subprocess.check_output(
                ['target/debug/examples/ex-driver', str(paths['prior']), str(key_file)],
                text=True, timeout=10))
            rust_files = {key: list(path.read_bytes()) for key, path in paths.items() if path.is_file()}
        differences = sorted(key for key in native.keys() | rust.keys() if native.get(key) != rust.get(key))
        if native_files != rust_files:
            differences.append('files')
        rows.append({'setting': setting, 'command': write, 'native': native, 'rust': rust,
                     'native_files': native_files, 'rust_files': rust_files, 'differences': differences})
        print(setting, write, differences, flush=True)
output.write_text(json.dumps(rows, ensure_ascii=False))
assert len(rows) == len(SETTINGS) * len(COMMANDS) and not any(row['differences'] for row in rows)
