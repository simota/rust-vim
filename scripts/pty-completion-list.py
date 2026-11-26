#!/usr/bin/env python3
"""固定VimとCtrl-Dによる候補一覧、ページ送り、入力への復帰を比較する。"""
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
output = Path(os.environ.get('RV_COMPLETION_LIST_PTY_OBSERVATIONS',
                             report.ROOT / 'target/completion-list-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'alpha\nnext\nlast\n'
cases = [
    ('commands', 'full', b':se', 80, [b'\x04', b'\x04', b'\t', b'\t']),
    ('after-full', 'full', b':se', 80, [b'\t', b'\x04', b'\t']),
    ('after-longest', 'longest,full', b':se', 80, [b'\t', b'\x04', b'\t']),
    ('files', 'full', b':edit pre', 80, [b'\x04', b'\t', b'\t']),
    ('unique', 'full', b':edit prefix-one', 80, [b'\x04', b'\t']),
    ('unknown-command', 'full', b':zunknown', 80, [b'\x04', b'\t']),
    ('unknown-file', 'full', b':edit zfile', 80, [b'\x04', b'\t']),
    ('special', 'full', b':silent echo hello', 80, [b'\x04']),
    ('search', 'full', b'/a', 80, [b'\x04']),
    ('after-second', 'full', b':se', 80, [b'\t', b'\t', b'\x04', b'\t', b'\t', b'\t']),
    ('after-second-file', 'full', b':edit pre', 80, [b'\t', b'\t', b'\x04', b'\t', b'\t']),
    ('with-menu', 'full', b':se', 80, [b'\t', b'\t', b'\x04', b'\t', b'\t']),
    ('literal-argument', 'full', b':print unused', 80, [b'\x04', b'x']),
    ('repeat-with-menu', 'list,full', b':se', 80, [b'\x04', b'\x04', b'\t', b'\t', b'\x04']),
    ('empty-file-matches', 'full', b':edit zfile', 80, [b'\x04', b'\x04', b'x']),
    ('empty-wildmode', '', b':se', 80, [b'\x04', b'\t', b'\t']),
    ('keep-cursor', 'full', b':seTAIL' + b'\x1b[D'*4, 80, [b'\x04', b'\t']),
    ('literal-delete', 'full', b':delete unused', 80, [b'\x04']),
    ('literal-yank', 'full', b':yank unused', 80, [b'\x04']),
    ('literal-number', 'full', b':number unused', 80, [b'\x04']),
    ('echo-argument', 'full', b':echo unused', 80, [b'\x04']),
    ('set-empty-candidates', 'full', b':set zunknown', 80, [b'\x04']),
    ('long-page', 'full', b':edit entry-', 30, [b'\x04', b' ', b'q']),
    ('short-page', 'full', b':edit entry-16', 30, [b'\x04', b'\t']),
    ('normal-key-argument', 'full', b':normal ZZ', 80, [b'\x04']),
    ('quit-argument', 'full', b':quit unused', 80, [b'\x04']),
    ('undo-argument', 'full', b':undo 12', 80, [b'\x04']),
    ('earlier-argument', 'full', b':earlier 10s', 80, [b'\x04']),
    ('move-argument', 'full', b':move 1', 80, [b'\x04']),
    ('mark-argument', 'full', b':mark x', 80, [b'\x04']),
    ('global-argument', 'full', b':global/x/p', 80, [b'\x04']),
    ('directory-prefix', 'full', b':edit dir/pre', 80, [b'\x04', b'\t']),
    ('escaped-filename', 'full', b':edit sp', 80, [b'\x04', b'\t']),
    ('file-directory-glob', 'full', b':edit d*/pre', 80, [b'\x04', b'\t']),
    ('ctrl-d-as-wildchar', 'full', b':se', 80, [b'\x04', b'\x04']),
    ('quoted-ctrl-d', 'full', b':se', 80, [b'\x16', b'\x04']),
    ('mapped-ctrl-d', 'full', b':se', 80, [b'Z', b'\t']),
    ('global-pattern', 'full', b':global/x', 80, [b'\x04']),
    ('global-file-body', 'full', b':g/x/edit dir/pre', 80, [b'\x04']),
    ('directory-only', 'full', b':edit di', 80, [b'\x04', b'\t']),
    ('backslash-filename', 'full', b':edit back', 80, [b'\x04', b'\t']),
    ('repeat-after-quit-page', 'full', b':edit entry-', 30, [b'\x04', b'q', b'\x04', b' ', b'q']),
    ('repeat-after-end-page', 'full', b':edit entry-', 30, [b'\x04', b'G', b'\x04', b'G']),
    ('move-back-after-repeat-page', 'full', b':edit entry-', 30, [b'\x04', b'q', b'\x04', b'b', b'q']),
    ('repeat-nomore-page', 'full', b':edit entry-', 30, [b'\x04', b'\x04']),
    ('resize-wider', 'full', b':se', 40, [b'\x04', (24, 80), b'\x04']),
    ('resize-narrower', 'full', b':se', 80, [b'\x04', (24, 40), b'\x04']),
    ('resize-height', 'full', b':se', 80, [b'\x04', (16, 80), b'\x04']),
    ('resize-with-menu', 'full', b':se', 80, [b'\x04', b'\t', (24, 40), b'\t']),
    ('resize-dismissed-page', 'full', b':edit entry-', 30, [b'\x04', b'q', (10, 45), b'\x04', b'q']),
    ('resize-ended-page', 'full', b':edit entry-', 30, [b'\x04', b'G', (10, 45), b'\x04', b'q']),
    ('resize-live-width-page', 'full', b':edit entry-', 30, [b'\x04', (8, 45), b' ', b'q']),
    ('resize-live-height-page', 'full', b':edit entry-', 30, [b'\x04', (10, 30), b' ', b'q']),
]
cases.extend([
    (f'resize-{name}-page', 'full', b':edit entry-', width, keys)
    for name, width, keys in (
        ('narrow-advance', 30, [b'\x04', (8, 20), b'j', b'q']),
        ('wide-narrow-advance', 45, [b'\x04', (8, 28), b' ', b'q']),
        ('shrink-height-advance', 30, [b'\x04', (6, 30), b'j', b'q']),
        ('grow-height-advance', 30, [b'\x04', (12, 30), b'j', b'q']),
        ('grow-height-quit', 30, [b'\x04', (12, 30), b'q']),
        ('twice', 30, [b'\x04', (10, 45), (8, 30), b'j', b'q']),
        ('with-back', 30, [b'\x04', b' ', (10, 45), b'k', b'q']),
        ('to-end', 30, [b'\x04', (10, 45), b'G', b'\x04', b'q']),
        ('with-menu-reopen', 30, [b'\x04', (10, 45), b'q', b'\t', b'\x08', b'\x04', b'q']),
        ('quit-edit', 30, [b'\x04', (10, 45), b'q', b'7', b'\x04', b'\t']),
    )
])
cases.extend([
    (f'resize-quit-at-column-{width}-page', 'full', b':edit entry-', 30,
     [b'\x04', (8, width), b'j', b'q'])
    for width in (13, 16, 18, 19, 20, 21, 25, 28, 29)
])
cases.extend([
    (f'resize-interrupt-at-column-{width}-page', 'full', b':edit entry-', 30,
     [b'\x04', (8, width), b'j', b'\x03'])
    for width in (16, 20, 21)
])
cases.extend([
    (f'resize-scrollback-{width}-{label}-page', 'full', b':edit entry-', 30,
     [b'\x04', (8, width), b' ', b'k', *forward, b'q'])
    for width in (16, 20, 21)
    for label, forward in (('back', []), ('back-forward', [b'j']))
])
cases.extend([
    (f'preceding-output-{prelude}-{geometry}-page', 'full', b':edit entry-', 30,
     [b'\x04', b' ', *resize, b'g', b'j', b' ', b'k', b'q'])
    for prelude in ('typed-config', 'two-commands', 'startup-config', 'print',
                    'long-print', 'option-query', 'multiple-options')
    for geometry, resize in (('static', []), ('resize', [(10, 45)]))
])


def normalize_source(value):
    if isinstance(value, str):
        return re.sub(r'(?<=<)[-\w]+(?=/source")', 'TMP', value)
    if isinstance(value, list):
        return [normalize_source(item) for item in value]
    if isinstance(value, dict):
        return {key: normalize_source(item) for key, item in value.items()}
    return value


# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('completion-list-native.json').read_text(encoding='utf-8'))
fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
records = []
with tempfile.TemporaryDirectory(prefix='rv-completion-list-') as directory:
    fixture = Path(directory)
    for name in ('prefix-one', 'prefix-two', 'space one', 'space two', 'back\\slash'):
        (fixture / name).write_bytes(original)
    (fixture / 'dir').mkdir()
    for name in ('pre-one', 'pre-two'):
        (fixture / 'dir' / name).write_bytes(original)
    for i in range(60):
        (fixture / f'entry-{i:02}').write_bytes(original)
    for name, mode, command, cols, keys in cases:
        row = {'name': name, 'mode': mode}
        config = f':set wildmode={mode} {"wildmenu" if "with-menu" in name else "nowildmenu"}\r'.encode()
        if name == 'ctrl-d-as-wildchar':
            config += b':set wc=4\r'
        if name == 'mapped-ctrl-d':
            config += b':cnoremap Z <C-D>\r'
        if name == 'repeat-nomore-page':
            config += b':set nomore\r'
        startup_config = None
        if name.startswith('preceding-output-startup-config-'):
            startup_config = fixture / 'settings.vim'
            startup_config.write_bytes(config.replace(b'\r', b'\n'))
            config = b''
        elif name.startswith('preceding-output-two-commands-'):
            config += b':set report=3\r'
        elif name.startswith('preceding-output-print-'):
            config += b':1print\r'
        elif name.startswith('preceding-output-long-print-'):
            config += b':1,3print\r\r'
        elif name.startswith('preceding-output-option-query-'):
            config += b':set report?\r'
        elif name.startswith('preceding-output-multiple-options-'):
            config += b':set report? number?\r\r'
        for side, native in [('native', True), ('rust', False)]:
            row[side] = report.observe(
                (name, original, config, command, False), b'', native,
                following=keys + [b'\x1b\x0c'], settle_command_escape=False,
                initial_size=(8 if name.endswith('-page') else 24, cols), cwd=fixture,
                startup_config=startup_config,
            )
            assert row[side]['saved'] == row[side]['source'] == list(original)
        normalize = normalize_source if name.startswith('preceding-output-') else lambda value: value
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
            assert snapshot == expected, ('fixed completion listing', name, side, expected, snapshot)
assert not fixed, ('unused fixed completion listings', list(fixed))
assert len(records) == len(cases) and not any(row['differences'] for row in records)
print(f'Explicit completion listing: {len(records)} Native/Main PTY pairs matched', flush=True)
