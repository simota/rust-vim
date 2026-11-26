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
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('unnamed-read-native.json').read_text(encoding='utf-8'))


def fixed_state(state, files, directory):
    prefix = str(directory) + '/'
    names = {key: [value[0].replace(prefix, './', 1) if value[0].startswith(prefix) else value[0], *value[1:]]
             if value is not None else None
             for key, value in state['registers'].items() if key in '%#'}
    return {'text': state['text'], 'cursor': state['cursor'], 'names': names,
            'mark': state['marks']['A'], 'files': files}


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
    fixture = fixed[len(rows)]
    assert fixture['input'] == [unnamed, flag, command]
    for editor, state, files in (('native', native, native_files), ('rust', rust, rust_files)):
        observed = fixed_state(state, files, root)
        assert observed == fixture['state'], ('fixed unnamed-read', len(rows), editor, fixture['state'], observed)
    rows.append({'unnamed': unnamed, 'setting': flag, 'command': command,
                 'native': native, 'rust': rust,
                 'native_files': native_files, 'rust_files': rust_files, 'differences': differences})
    print(unnamed, flag, repr(command), differences, flush=True)
output.write_text(json.dumps(rows, ensure_ascii=False))
assert len(rows) == len(CASES) and not any(row['differences'] for row in rows)
assert len(fixed) == len(rows), ('unused fixed file cases', len(fixed), len(rows))
