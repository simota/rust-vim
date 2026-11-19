#!/usr/bin/env python3
"""固定Vimとwildmodeによる連続補完、候補一覧、取消を比較する。"""
import importlib.util
import json
import os
from pathlib import Path
import tempfile

path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', path)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_WILDMODE_PTY_OBSERVATIONS',
                             report.ROOT / 'target/wildmode-completion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'alpha\nnext\nlast\n'
tabs = [b'\t'] * 5
cases = [
    ('full', 'full', b':se', 80, tabs),
    ('none', '', b':se', 80, tabs),
    ('longest', 'longest', b':se', 80, tabs),
    ('longest-full', 'longest,full', b':se', 80, tabs),
    ('unique', 'longest,full', b':colo', 80, tabs),
    ('longest-and-full', 'longest:full', b':se', 80, tabs),
    ('list', 'list', b':se', 80, tabs),
    ('list-then-full', 'list,full', b':se', 80, tabs),
    ('list-and-full', 'list:full', b':se', 80, tabs),
    ('longest-then-list', 'longest,list', b':se', 80, tabs),
    ('list-and-longest', 'list:longest', b':se', 80, tabs),
    ('full-then-list', 'full,list', b':se', 80, tabs),
    ('unchanged-longest', 'longest,full', b':set wildm', 80, tabs),
    ('only-unchanged-longest', 'longest', b':set wild', 80, tabs),
    ('lastused-without-buffers', 'lastused', b':se', 80, tabs),
    ('middle-of-command', 'longest,full', b':seTAIL' + b'\x1b[D' * 4, 80, tabs),
    ('list-in-two-columns', 'list:full', b':se', 28, tabs),
    ('show-then-reverse', 'list:full', b':se', 80, [b'\t', b'\x1b[Z', b'\x10', b'\x0e', b'\t']),
    ('file-longest', 'longest,full', b':edit pre', 80, tabs),
    ('file-list', 'list,full', b':edit pre', 80, tabs),
    ('one-file', 'list:longest,full', b':edit prefix-one', 80, tabs),
    ('file-escaped-prefix', 'longest,full', b':edit sp', 80, tabs),
    ('four-stages', 'longest,list,full,longest', b':se', 80, tabs),
    ('trailing-comma', 'full,', b':se', 80, tabs),
    ('trailing-colon', 'full:', b':se', 80, tabs),
    ('prefix-overwrite', 'full,longest,full', b':se', 80, tabs),
    ('list-width-24', 'list:full', b':se', 24, tabs),
    ('list-width-25', 'list:full', b':se', 25, tabs),
    ('list-width-26', 'list:full', b':se', 26, tabs),
    ('list-escaped-filename', 'list,full', b':edit sp', 80, tabs),
    ('list-no-extension', 'list:longest,full', b':set wild', 80, tabs),
    ('file-glob-no-common-prefix', 'longest,full', b':edit *', 80, tabs),
    ('file-glob-with-prefix', 'longest,full', b':edit p*o', 80, tabs),
    ('control-l-commands', 'full', b':se', 80, [b'\x0c', b'\t', b'\x0c', b'\x10', b'\x0e']),
    ('control-l-unique', 'full', b':colo', 80, [b'\x0c', b'\x10']),
    ('control-l-after-cycle', 'full', b':se', 80, [b'\t', b'\t', b'\x0c', b'\t']),
    ('control-l-then-list', 'list,full', b':se', 80, [b'\x0c', b'\t', b'\t']),
    ('control-l-middle', 'full', b':seTAIL' + b'\x1b[D' * 4, 80, [b'\x0c']),
    ('control-l-no-match', 'full', b':set zzmissing', 80, [b'\x0c']),
    ('control-l-literal', 'full', b':set nu=', 80, [b'\x0c']),
    ('control-l-mapping-no-match', 'full', b':nmap missing', 80, [b'\x0c']),
    ('control-l-file', 'full', b':edit pre', 80, [b'\x0c', b'\t', b'\x0c', b'\x10']),
    ('control-l-file-glob', 'full', b':edit p*o', 80, [b'\x0c', b'\t']),
    ('control-a-commands', 'full', b':se', 80, [b'\x01', b'\x10', b'\t']),
    ('control-a-after-cycle', 'full', b':se', 80, [b'\t', b'\t', b'\x01']),
    ('control-a-after-longest', 'full', b':se', 80, [b'\x0c', b'\x01']),
    ('control-a-middle', 'full', b':seTAIL' + b'\x1b[D' * 4, 80, [b'\x01']),
    ('control-a-no-match', 'full', b':set zzmissing', 80, [b'\x01']),
    ('control-a-literal', 'full', b':set nu=', 80, [b'\x01']),
    ('control-a-escaped-files', 'full', b':edit sp', 80, [b'\x01']),
    ('control-a-file-cycle', 'full', b':edit pre', 80, [b'\t', b'\x01', b'\x10']),
    ('control-a-ignores-wildmode', 'list,longest', b':se', 80, [b'\x01']),
]
records = []
with tempfile.TemporaryDirectory(prefix='rv-wildmode-') as directory:
    fixture = Path(directory)
    for name in ('prefix-one', 'prefix-two', 'space one', 'space two'):
        (fixture / name).write_bytes(original)
    for name, mode, command, cols, keys in cases:
        row = {'name': name, 'mode': mode}
        config = f':set wildmode={mode}\r'.encode()
        for side, native in [('native', True), ('rust', False)]:
            row[side] = report.observe(
                (name, original, config, command, False), b'', native,
                following=keys + [b'\x1b\x0c'], settle_command_escape=False,
                initial_size=(24, cols), cwd=fixture,
            )
            assert row[side]['saved'] == row[side]['source'] == list(original)
        row['differences'] = [field for field in ('post', 'acknowledged', 'following', 'source',
                              'saved', 'exit', 'restored') if row['native'][field] != row['rust'][field]]
        records.append(row)
        output.write_text(json.dumps(records))
        print(name, row['differences'], flush=True)
assert len(records) == len(cases) and not any(row['differences'] for row in records)
print(f'Wildmode completion: {len(records)} Native/Main PTY pairs matched', flush=True)
