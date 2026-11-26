#!/usr/bin/env python3
"""Compare the alternate filename and file contents after Ex read and write."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

from differential import vim_state


initial = 'head\n  second\nlast'
originals = {'vim-input': initial.encode() + b'\n', 'previous': b'previous\n',
             'readable': b'inserted\n', 'existing': b'existing\n'}
commands = [
    ('read', 'a', '2read {readable}'),
    ('read-current', 'a', '0read'),
    ('read-named-current', 'a', '0read %'),
    ('read-missing', 'a', '2read {missing}'),
    ('write', 'A', 'write {new}'),
    ('write-range', 'A', '2write {new}'),
    ('write-current', 'A', 'write %'),
    ('write-existing', 'A', 'write {existing}'),
    ('write-append', 'A', 'write >> {existing}'),
    ('write-failed', 'A', 'write {bad}'),
]
output = Path(os.environ.get('RV_FILE_ALTERNATE_OBSERVATIONS', 'target/file-alternate-differential.json'))
output.parent.mkdir(parents=True, exist_ok=True)
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('file-alternate-native.json').read_text(encoding='utf-8'))


def fixed_state(state, files, directory):
    prefix = str(directory) + '/'
    names = {key: [value[0].replace(prefix, './', 1) if value[0].startswith(prefix) else value[0], *value[1:]]
             if value is not None else None
             for key, value in state['registers'].items() if key in '%#'}
    return {'text': state['text'], 'cursor': state['cursor'], 'names': names,
            'mark': state['marks']['A'], 'files': files}


rows = []
for label, flag, command in commands:
    for prior in (False, True):
        for setting in ('', f':set cpo-={flag}\r', f':set cpo-={flag}\r:set cpo+={flag}\r'):
            with tempfile.TemporaryDirectory(prefix='rv-file-alternate-') as directory:
                root = Path(directory)
                paths = {name: root / name for name in (*originals, 'new', 'missing')}
                paths['bad'] = root / 'absent' / 'file'
                for name, body in originals.items():
                    paths[name].write_bytes(body)
                setup = f':edit {paths["previous"]}\r:edit #\r' if prior else ''
                keys = setup + setting + ':' + command.format_map(paths) + '\r'
                native = vim_state(initial, keys, root, observed_registers='.:/%#',
                                   observed_marks='ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'\x60"<>')
                expected_files = {name: list(path.read_bytes()) for name, path in paths.items() if path.is_file()}
                for name, path in paths.items():
                    if name in originals:
                        path.write_bytes(originals[name])
                    elif path.is_file():
                        path.unlink()
                key_file = root / 'keys'
                key_file.write_text(keys)
                rust = json.loads(subprocess.check_output(
                    ['target/debug/examples/ex-driver', str(paths['vim-input']), str(key_file)],
                    text=True, timeout=10))
                actual_files = {name: list(path.read_bytes()) for name, path in paths.items() if path.is_file()}
            differences = sorted(key for key in native.keys() | rust.keys() if native.get(key) != rust.get(key))
            if expected_files != actual_files:
                differences.append('files')
            fixture = fixed[len(rows)]
            assert fixture['input'] == [label, prior, setting]
            for editor, state, files in (('native', native, expected_files), ('rust', rust, actual_files)):
                observed = fixed_state(state, files, root)
                assert observed == fixture['state'], ('fixed file-alternate', len(rows), editor, fixture['state'], observed)
            rows.append({'case': label, 'prior': prior, 'setting': setting, 'native': native, 'rust': rust,
                         'native_files': expected_files, 'rust_files': actual_files, 'differences': differences})
            print(label, prior, repr(setting), differences, flush=True)
output.write_text(json.dumps(rows, ensure_ascii=False))
assert len(rows) == len(commands) * 6 and not any(row['differences'] for row in rows)
assert len(fixed) == len(rows), ('unused fixed file cases', len(fixed), len(rows))
