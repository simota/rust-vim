#!/usr/bin/env python3
"""固定Vimとwildmodeによる連続補完、候補一覧、取消を比較する。"""
import importlib.util
import json
import os
import re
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
    ('unchanged-longest-list', 'longest,list,full', b':set wild', 80, tabs),
    ('unchanged-longest-full-list', 'longest,full,list', b':set wild', 80, tabs),
    ('unchanged-file-longest-list', 'longest,list,full', b':edit prefix-', 80, tabs),
    ('later-list-longest', 'full,list:longest,full', b':set wild', 80, tabs),
    ('wildmenu-unchanged-longest-full', 'longest,full', b':set wild', 80, tabs),
    ('wildmenu-extended-longest-full', 'longest,full', b':se', 80, tabs),
    ('wildmenu-list-and-full', 'list:full', b':se', 80, tabs),
    ('wildmenu-list-then-full', 'list,full', b':se', 80, tabs),
    ('unchanged-longest-lastused', 'longest:lastused,list,full', b':set wild', 80, tabs),
    ('wildmenu-scroll-arrows', 'longest,full', b':set wild', 40,
     [b'\t'] * 7 + [b'\x1b[D'] * 3 + [b'\x1b[C'] * 2),
    ('wildmenu-file-spaces', 'full', b':edit sp', 80, tabs),
    ('wildmenu-file-spaces-narrow', 'longest,full', b':edit sp', 25, tabs),
    ('wildmenu-file-backslash', 'full', b':edit bs', 80, tabs),
    ('wildmenu-shrink', 'longest,full', b':set wild', 80,
     [b'\t'] * 6 + [(24, 40), b'\x1b[D', b'\x1b[C']),
    ('wildmenu-grow', 'longest,full', b':set wild', 40,
     [b'\t'] * 6 + [(24, 80), b'\x1b[D', b'\x1b[C']),
    ('wildmenu-list-arrows', 'list', b':se', 80, [b'\t', b'\x1b[C', b'\x1b[D']),
    ('wildmenu-list-controls', 'list', b':se', 80, [b'\t', b'\x0e', b'\x10']),
    ('wildmenu-list-longest-arrows', 'list:longest', b':se', 80,
     [b'\t', b'\x1b[C', b'\x1b[D']),
    ('wildmenu-list-shift-tab', 'list', b':se', 80, [b'\t', b'\x1b[Z', b'\x1b[C']),
    ('wildmenu-longest-controls', 'longest', b':se', 80, [b'\t', b'\x0e', b'\x10']),
    ('wildmenu-longest-control-then-arrow', 'longest', b':se', 80, [b'\t', b'\x0e', b'\x1b[D']),
    ('wildmenu-control-l-then-control', 'longest', b':se', 80, [b'\x0c', b'\x0e', b'\x10']),
    ('wildmenu-list-narrow', 'list', b':se', 28, [b'\t', b'\x1b[C', b'\x1b[D']),
    ('wildmenu-file-list-cycles', 'list', b':edit sp', 40, [b'\t', b'\x1b[C', b'\x0e', b'\x10']),
    ('wildmenu-first-shift-tab-list', 'list', b':se', 80, [b'\x1b[Z', b'\x1b[C', b'\x0e']),
    ('wildmenu-first-shift-tab-longest', 'longest', b':se', 80, [b'\x1b[Z', b'\x10']),
    ('wildmenu-list-longest-full-combined', 'list:longest:full', b':se', 80,
     [b'\t', b'\t', b'\x1b[C', b'\x0e', b'\x10']),
    ('wildmenu-longest-combined-in-second', 'longest,longest:full', b':se', 80,
     [b'\t', b'\t', b'\x1b[C', b'\x0e', b'\x10']),
    ('wildmenu-list-combined-in-second', 'list,list:longest:full', b':se', 80,
     [b'\t', b'\t', b'\x1b[C', b'\x0e', b'\x10']),
]
narrow_cases = [
    (f'{menu}-wrapped-{cols}', 'longest,full', b':set wild', cols, tabs[:3])
    for menu in ('wildmenu', 'nowildmenu')
    for cols in (12, 14, 16, 17, 18)
] + [
    (f'{menu}-wrapped-full-{cols}', 'full', b':set wild', cols, tabs[:3])
    for menu in ('wildmenu', 'nowildmenu')
    for cols in (12, 16, 17, 18)
] + [
    ('wildmenu-wrapped-longest-control', 'longest,full', b':set wild', 16, [b'\x0c', b'\x0e', b'\x0e']),
    ('wildmenu-wrapped-longest-list', 'longest,list', b':set wild', 12, tabs[:2]),
    ('wildmenu-wrapped-longest-resize', 'longest,full', b':set wild', 16, [b'\t', b'\t', (24, 25), b'\x1b[C']),
    ('wildmenu-wrapped-no-matches', 'full', b':set nomatch', 15, tabs[:1]),
    ('wildmenu-wrapped-combined', 'longest:full', b':set wild', 12, tabs[:3]),
    ('wildmenu-wrapped-list-first', 'list:full', b':set wild', 12, tabs[:3]),
    ('wildmenu-wrapped-reverse', 'full', b':set wild', 16, [b'\x1b[Z', b'\x1b[Z', b'\t']),
    ('wildmenu-wrapped-move-and-edit', 'full', b':set wild', 16, [b'\t', b'\t', b'\x08', b'\t']),
    ('wildmenu-wrapped-longest-then-menu', 'full', b':set wild', 12, [b'\x0c', b'\t', b'\x10']),
    ('wildmenu-wrapped-longest-then-menu-wide', 'full', b':set wild', 13, [b'\x0c', b'\t', b'\x10']),
    ('wildmenu-wrapped-reverse-then-edit', 'full', b':set wild', 17, [b'\x1b[Z', b'\t', b'\x08', b'\t']),
    ('wildmenu-wrapped-reverse-then-edit-wide', 'full', b':set wild', 20, [b'\x1b[Z', b'\t', b'\x08', b'\t']),
]
cases.extend(narrow_cases)
cases.extend([
    (f'wildmenu-wrapped-status-two-{label}-{width}', 'full', b':set wild', width,
     [b'\x1b[Z', b'\t', *tail])
    for label, tail in [
        ('type', [b'\x08', b'c', b'\t', b'\x1b[D']),
        ('reopen', [b'\x08', b'\t']),
        ('resize', [b'\x08', (24, 23), b'\t']),
        ('execute', [b'\x08', b'\r']),
    ] for width in (17, 18)
])


def normalize_status_path(value):
    if isinstance(value, dict):
        return {key: normalize_status_path(item) for key, item in value.items()}
    if isinstance(value, list):
        return [normalize_status_path(item) for item in value]
    if isinstance(value, str):
        return re.sub(r'^<([\w-]+)/source$', lambda m: '<' + '_' * len(m[1]) + '/source', value)
    return value


cases.extend([
    (f'wildmenu-wrapped-list-{status}-{width}', 'full', b':set wild', width,
     [b'\x1b[Z', b'\t', b'\x04', b'\t', b'\x08'])
    for status in ('default', 'status-two') for width in (16, 17, 18)
])
cases.extend([
    (f'wildmenu-wrapped-list-status-two-{label}-{width}', 'full', b':set wild', width,
     [b'\x1b[Z', b'\t', *before_list, b'\x04', b'\t', b'\x08'])
    for label, before_list in [('delayed', [b'\x08', b'd']), ('repeat', [b'\x04'])]
    for width in (17, 19)
])
cases.extend([
    (f'wildmenu-wrapped-heading-{status}-{label}-{width}', 'full', command, width,
     [*before_list, b'\x04', b'\t', b'\x08'])
    for status in ('default', 'status-two') for width in (16, 17, 18)
    for label, command, before_list in (
        ('typed', b':set wildignorecase', []),
        ('selected', b':set wild', [b'\x1b[Z', *tabs]),
    )
])
cases.extend([
    (f'wildmenu-wrapped-heading-{label}-{width}', 'full', command, width, keys)
    for width in (16, 19)
    for label, command, keys in (
        ('three-rows', b':set report=1 report=2 report=3 wildignorecase', [b'\x04', b'\t', b'\x08']),
        ('repeat', b':set report=1 report=2 report=3 report=4 report=5 wildignorecase',
         [b'\x04', b'\x04', b'\x08']),
    )
])


# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(path.with_name('wildmode-completion-native.json').read_text(encoding='utf-8'))
fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
records = []
with tempfile.TemporaryDirectory(prefix='rv-wildmode-') as directory, \
        tempfile.TemporaryDirectory(prefix='rv-wildmode-backslash-') as backslashes:
    fixture = Path(directory)
    for name in ('prefix-one', 'prefix-two', 'space one', 'space two'):
        (fixture / name).write_bytes(original)
    for name in (r'bs\one', r'bs\two'):
        (Path(backslashes) / name).write_bytes(original)
    for name, mode, command, cols, keys in cases:
        row = {'name': name, 'mode': mode}
        menu = ' wildmenu' if name.startswith('wildmenu-') else ''
        status = ' laststatus=2' if '-status-two-' in name else ''
        config = f':set wildmode={mode}{menu}{status}\r'.encode()
        startup_config = None
        if '-wrapped-' in name:
            startup_config = fixture / 'settings.vim'
            startup_config.write_bytes(config.rstrip(b'\r') + b'\n')
            config = b''
        cwd = Path(backslashes) if name == 'wildmenu-file-backslash' else fixture
        for side, native in [('native', True), ('rust', False)]:
            row[side] = report.observe(
                (name, original, config, command, False), b'', native,
                following=keys + [b'\x1b\x0c'], settle_command_escape=False,
                initial_size=(24, cols), cwd=cwd, startup_config=startup_config,
            )
            assert row[side]['saved'] == row[side]['source'] == list(original)
        normalize = normalize_status_path if status else lambda value: value
        observed = {
            side: {field: normalize(row[side][field]) for field in fields}
            for side in ('native', 'rust')
        }
        row['differences'] = [field for field in fields
                              if observed['native'][field] != observed['rust'][field]]
        records.append(row)
        output.write_text(json.dumps(records))
        print(name, row['differences'], flush=True)
        expected = fixed.pop(name)
        for side, snapshot in observed.items():
            assert snapshot == expected, ('fixed wildmode completion', name, side, expected, snapshot)
assert not fixed, ('unused fixed wildmode cases', list(fixed))
assert len(records) == len(cases) and not any(row['differences'] for row in records)
print(f'Wildmode completion: {len(records)} Native/Main PTY pairs matched', flush=True)
