#!/usr/bin/env python3
"""固定Vimと横一列の候補表示と移動を比較する。"""
import importlib.util
import json
import os
from pathlib import Path
import tempfile

module = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', module)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_WILDMENU_PTY_OBSERVATIONS',
                             report.ROOT / 'target/wildmenu-completion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'alpha\nnext\nlast\n'
tabs = [b'\t'] * 6
left, right, up, down, backtab = (b'\x1b[D', b'\x1b[C', b'\x1b[A', b'\x1b[B', b'\x1b[Z')
cases = [
    ('full', 'full', b':se', 80, tabs),
    ('narrow', 'full', b':se', 25, tabs),
    ('longest-then-full', 'longest,full', b':se', 80, tabs),
    ('longest-and-full', 'longest:full', b':se', 80, tabs),
    ('list-and-full', 'list:full', b':se', 80, tabs),
    ('list-then-full', 'list,full', b':se', 80, tabs),
    ('full-then-list', 'full,list', b':se', 80, tabs),
    ('full-then-list-and-full', 'full,list:full', b':se', 80, tabs),
    ('full-then-list-and-longest', 'full,list:longest', b':se', 80, tabs),
    ('unique', 'full', b':wr', 80, tabs[:2]),
    ('reverse', 'full', b':se', 80, [backtab, backtab, b'\t', left, right, b'\x10']),
    ('right-left', 'full', b':se', 80, [b'\t', right, left, left, right]),
    ('file', 'full', b':edit pre', 80, tabs[:4]),
    ('down', 'full', b':edit tr', 80, [b'\t', down, b'\t', down]),
    ('up-after-down', 'full', b':edit tr', 80, [b'\t', down, up, b'\t']),
    ('up-from-child', 'full', b':edit tree/', 80, [b'\t', up, b'\t']),
    ('up-from-root', 'full', b':edit tr', 80, [b'\t', up, b'\t']),
    ('down-on-file', 'full', b':edit pre', 80, [b'\t', down, b'\t']),
    ('control-l-then-menu', 'full', b':se', 80, [b'\x0c', b'\t', b'\x0c', b'\t', right]),
    ('control-l-in-menu', 'full', b':se', 80, [b'\t', right, b'\x0c', right]),
    ('control-a-in-menu', 'full', b':se', 80, [b'\t', b'\t', b'\x01', right]),
    ('control-a-restores-status-on-next-cycle', 'full', b':se', 80,
     [b'\t', b'\x01', b'\x1b\x0c', b':set ls?\r', b':se\t', b'\x1b\x0c', b':set ls?\r']),
    ('explicit-status-and-flags', 'full', b':set ls=2', 80,
     [b'\r', b':set modified\r', b':set readonly\r', b':set nomodified\r', b':set ls&\r']),
    ('status-resizes-viewport', 'full', b':set ls=2', 80,
     [b'\r', b'G', b':set ls=0\r', b'\x0c'], b'alpha\n' + b'line\n' * 30 + b'last\n'),
]
directory_cases = [
    ('up-after-file-list', 'list', b':edit pre', 80, [b'\t', up, right]),
    ('up-after-file-list-longest', 'list:longest', b':edit pre', 80, [b'\t', up, right]),
    ('up-after-file-longest', 'longest', b':edit pre', 80, [b'\t', up, right]),
    ('up-after-explicit-relative-path', 'full', b':edit ./pre', 80, [b'\t', up]),
    ('up-from-current-file-match', 'full', b':edit **/a*', 80, [b'\t', up]),
    ('down-from-parent', 'full', b':edit ../', 80, [b'\t', left, down]),
    ('down-after-selecting-listed-directory', 'list', b':edit tr', 80, [b'\t', right, down]),
    ('list-keeps-globbed-directory', 'list', b':edit tree/*/a', 80, [b'\t', right]),
    ('list-shortens-escaped-directory', 'list', br':edit stars\*/in', 80, [b'\t', right]),
    ('up-to-single-candidate', 'full', b':edit single/sub/a', 80,
     [b'\t', up, b'\x1b\x0c', b':set ls?\r']),
    ('up-after-explicit-list', 'list', b':edit pre', 80, [b'\x04', up, right]),
    ('up-after-editing-explicit-list-prefix', 'list', b':edit pre', 80, [b'\x04', b'f', up, right]),
    ('up-after-empty-explicit-list', 'list', b':edit nomatches', 80, [b'\x04', up, right]),
    ('up-after-unique-explicit-list', 'list', b':edit prefix-one', 80, [b'\x04', up, right]),
    ('up-without-file-completion', 'list', b':edit pre', 80, [up, right]),
    ('down-after-explicit-list', 'list', b':edit tree/', 80, [b'\x04', down, right]),
    ('up-after-explicit-list-with-suffix', 'list', b':edit preTAIL' + left * 4, 80,
     [b'\x04', up, right]),
    ('right-after-explicit-list', 'list', b':edit preTAIL' + left * 4, 80, [b'\x04', right]),
    ('up-after-reopening-prompt', 'list', b':edit pre', 80,
     [b'\x04', b'\x1b\x0c', b':edit pre', up]),
]


def make_fixture(directory, extra=()):
    fixture = Path(directory) / 'work'
    fixture.mkdir()
    names = ('../parent-a', '../parent-b', 'prefix-one', 'prefix-two',
             'tree/leaf', 'tree/deep/a', 'treehouse/leaf')
    for name in names + extra:
        path = fixture / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(original)
    return fixture


# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('wildmenu-completion-native.json').read_text(encoding='utf-8'))
records = []
with tempfile.TemporaryDirectory(prefix='rv-wildmenu-') as directory, \
        tempfile.TemporaryDirectory(prefix='rv-wildmenu-paths-') as paths:
    fixture = make_fixture(directory)
    navigation_fixture = make_fixture(paths, (
        'tree/deep/aa', 'stars*/inside-a', 'stars*/inside-b', 'single/sub/a', 'single/sub/aa',
    ))
    inputs = [(fixture, case) for case in cases]
    inputs.extend((navigation_fixture, case) for case in directory_cases)
    for cwd, (name, mode, command, cols, keys, *contents) in inputs:
        row = {'name': name, 'mode': mode}
        config = f':set wildmenu wildmode={mode}\r'.encode()
        text = contents[0] if contents else original
        for side, native in [('native', True), ('rust', False)]:
            row[side] = report.observe(
                (name, text, config, command, False), b'', native,
                following=keys + [b'\x1b\x0c'], settle_command_escape=False,
                initial_size=(24, cols), cwd=cwd,
            )
            assert row[side]['saved'] == row[side]['source'] == list(text)
        row['differences'] = [field for field in ('post', 'acknowledged', 'following', 'source',
                              'saved', 'exit', 'restored') if row['native'][field] != row['rust'][field]]
        records.append(row)
        output.write_text(json.dumps(records))
        print(name, row['differences'], flush=True)
        fields = ('post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
        expected_state = fixed.pop(name)
        for editor in ('native', 'rust'):
            snapshot = {field: row[editor][field] for field in fields}
            assert snapshot == expected_state, ('fixed wildmenu-completion', name, editor, expected_state, snapshot)
assert len(records) == len(inputs) and not any(row['differences'] for row in records)
print(f'Wildmenu completion: {len(records)} Native/Main PTY pairs matched', flush=True)
assert not fixed, ('unused fixed terminal observations', list(fixed))
