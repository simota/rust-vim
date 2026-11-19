#!/usr/bin/env python3
"""固定VimとCtrl-Dによる候補一覧、ページ送り、入力への復帰を比較する。"""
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
]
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
        for side, native in [('native', True), ('rust', False)]:
            row[side] = report.observe(
                (name, original, config, command, False), b'', native,
                following=keys + [b'\x1b\x0c'], settle_command_escape=False,
                initial_size=(8 if name.endswith('-page') else 24, cols), cwd=fixture,
            )
            assert row[side]['saved'] == row[side]['source'] == list(original)
        row['differences'] = [field for field in ('post', 'acknowledged', 'following', 'source',
                              'saved', 'exit', 'restored') if row['native'][field] != row['rust'][field]]
        records.append(row)
        output.write_text(json.dumps(records))
        print(name, row['differences'], flush=True)
assert len(records) == len(cases) and not any(row['differences'] for row in records)
print(f'Explicit completion listing: {len(records)} Native/Main PTY pairs matched', flush=True)
