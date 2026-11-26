#!/usr/bin/env python3
"""fileignorecase・wildignorecaseの補完と内部globを固定Vimと比較する。"""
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
output = Path(os.environ.get('RV_FIC_PTY', report.ROOT / 'target/fileignorecase-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
initial = b'original\nnext\n'
complete = [
    ('sensitive-order', b'nofic nowic', b':edit a\t', [b'\t', b'\t']),
    ('wild-case-order', b'nofic wic', b':edit a\t', [b'\t', b'\t', b'\t']),
    ('file-case-order', b'fic nowic', b':edit a\t', [b'\t', b'\t', b'\t']),
    ('file-case-ignore-suffix', b'fic nowic wig=*.o', b':edit a\t', [b'\t', b'\t']),
    ('wild-case-ignore-suffix', b'nofic wic wig=*.o', b':edit a\t', [b'\t', b'\t']),
    ('file-case-ascii-start', b'fic nowic', b':edit K\t', [b'\t']),
    ('file-case-embedded-unicode', b'fic nowic', b':edit xK\t', [b'\t']),
    ('file-case-unicode-order', b'fic nowic', ':edit ſ\t'.encode(), [b'\t']),
    ('file-case-unicode', b'fic nowic', ':edit ä\t'.encode(), []),
    ('file-case-literal-prefix', b'fic nowic', b':edit nested/n\t', []),
    ('wild-case-literal-prefix', b'fic wic', b':edit nested/n\t', []),
]
actions = [
    ('file-case-edit-wild', b'fic nowic', b':edit ALP*.txt\r', b'Alpha.txt\n'),
    ('file-case-read-wild', b'fic nowic', b':read ALP*.txt\r', b'original\nAlpha.txt\nnext\n'),
    ('file-case-edit-explicit', b'fic nowic', b':edit alpha.txt\r', b''),
    ('file-case-read-explicit', b'fic nowic', b':read alpha.txt\r', initial),
    ('wild-case-path-edit', b'nofic wic', b':edit nested/n*.TXT\r', b'Nested/Name.txt\n'),
    ('file-case-dir-exact', b'fic nowic', b':edit Nested/n*.TXT\r', b'Nested/Name.txt\n'),
    ('file-case-dir-inexact', b'fic nowic', b':edit nested/n*.TXT\r', b''),
    ('both-case-dir-inexact', b'fic wic', b':edit nested/n*.TXT\r', b''),
    ('missing-parent', b'nofic nowic', b':edit missing/new.txt\r', b''),
    ('non-directory-parent', b'nofic nowic', b':edit Alpha.txt/new.txt\r', b''),
    ('missing-parent-read', b'nofic nowic', b':read missing/new.txt\r', initial),
    ('file-case-suffix', b'fic nowic su=.o', b':edit choice*\r', b'choice.C\n'),
    ('file-case-filter', b'fic nowic wig=*.c su=.o', b':edit choice*\r', b'choice.O\n'),
    ('shell-single', b'nofic nowic wig=*.C', b':edit `echo Dup.c`\r', b'Dup.c\n'),
    ('shell-filtered', b'fic nowic wig=*.C', b':edit `echo Dup.c`\r', initial),
    ('shell-casefold-off', b'fic nowic', b':edit `echo dUp.c`\r', b''),
    ('shell-brace-ignore', b'fic nowic sh=/bin/bash wig=*.C', b':edit {Dup.c,Nested/Name.txt}\r',
     b'Nested/Name.txt\n'),
    ('shell-brace-suffix', b'fic nowic sh=/bin/bash su=.C', b':edit {Dup.c,Nested/Name.txt}\r',
     b'Nested/Name.txt\n'),
]
aliases = [
    ('file-case-buffer-alias', b'fic nowic', b':edit Alpha.txt\r',
     [b':edit ./alpha.txt\r'], b'Alpha.txt\n'),
    ('file-case-existing-alias', b'fic nowic', b':edit Dup.c\r',
     [b':edit dup.C\r'], b'Dup.c\n'),
    ('file-case-unicode-alias', b'fic nowic', ':edit K.log\r'.encode(),
     [b':edit k.log\r'], 'K.log\n'.encode()),
    ('file-case-relative-absolute', b'fic nowic', b':edit Alpha.txt\r',
     [b':edit <fixture>/alpha.txt\r'], b'Alpha.txt\n'),
    ('file-case-absolute-relative', b'fic nowic', b':edit <fixture>/Alpha.txt\r',
     [b':edit alpha.txt\r'], b'Alpha.txt\n'),
    ('file-case-normalized-alias', b'fic nowic', b':edit Alpha.txt\r',
     [b':edit Nested/../alpha.txt\r'], b'Alpha.txt\n'),
    ('file-case-physical-parent', b'fic nowic', b':edit Physical/Real.txt\r',
     [b':edit Link/../real.txt\r'], b'Physical/Real.txt\n'),
    ('file-case-write-alias', b'fic nowic', b':edit Alpha.txt\r',
     [b'A changed\x1b', b':write alpha.txt\r', b':edit! Alpha.txt\r'], b'Alpha.txt changed\n'),
    ('file-case-write-absolute', b'fic nowic', b':edit Alpha.txt\r',
     [b'A changed\x1b', b':write <fixture>/alpha.txt\r', b':edit! Alpha.txt\r'],
     b'Alpha.txt changed\n'),
    ('sensitive-existing-buffer', b'nofic nowic', b':edit Dup.c\r',
     [b':edit dup.C\r'], b'dup.C\n'),
]
def footer_ends_with(suffix):
    return lambda screen: screen['rows'][-1].endswith(suffix)


shell_reports = {
    'shell-single': '1L, 6B',
    'shell-casefold-off': '[New]',
    'shell-brace-ignore': '1L, 16B',
    'shell-brace-suffix': '1L, 16B',
}
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('fileignorecase-native.json').read_text(encoding='utf-8'))
fixed_names = set(fixed)
records = []
fixtures = ('Alpha.txt', 'alpha.c', 'Albanana.txt', 'ALP.o', 'alpha.O', 'alpine.c',
            'Ärger.txt', 'Nested/Name.txt', 'choice.C', 'choice.O', 'Dup.c', 'dup.C',
            'K.txt', 'K.log', 'S.txt', 'ſ.log', 'xK.txt', 'xK.txt', 'Physical/Real.txt')
for name, settings, keys, following, expected, cleanup in [
    *((name, flags, keys, later, initial, b'\x1b') for name, flags, keys, later in complete),
    *((name, flags, keys, [], result, b'') for name, flags, keys, result in actions),
    *((name, flags, keys, later, result, b'') for name, flags, keys, later, result in aliases),
]:
    with tempfile.TemporaryDirectory(prefix='rust-vim-fic-') as temporary:
        root = Path(temporary)
        for filename in fixtures:
            file = root / filename
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_bytes(filename.encode() + b'\n')
        (root / 'Physical/Deep').mkdir()
        (root / 'Link').symlink_to('Physical/Deep', target_is_directory=True)
        directory = os.fsencode(root)
        keys = keys.replace(b'<fixture>', directory)
        following = [keys.replace(b'<fixture>', directory) for keys in following]
        config = b':set wildmode=full su=.o wig= ' + settings + b'\r'
        case = (name, initial, config, keys, False)
        row = {'name': name, 'expected': list(expected)}
        ready = None
        following_ready = {}
        if following and keys.startswith(b':edit ') and keys.endswith(b'\r'):
            before = 10 if expected == b'Alpha.txt changed\n' else len(expected)
            ready = footer_ends_with(f'1L, {before}B')
            following_ready = {
                keys: footer_ends_with(f'1L, {len(expected)}B')
                for keys in following if keys.startswith(b':edit')
            }
            following_ready.update({
                keys: footer_ends_with(f'1L, {len(expected)}B written')
                for keys in following if keys.startswith(b':write')
            })
        if name in ('file-case-read-explicit', 'missing-parent-read'):
            ready = footer_ends_with(keys.removeprefix(b':read ').rstrip().decode())
        if report_suffix := shell_reports.get(name):
            ready = footer_ends_with(report_suffix)
        for native, side in [(True, 'native'), (False, 'rust')]:
            (root / 'Alpha.txt').write_bytes(b'Alpha.txt\n')
            (root / 'alpha.txt').unlink(missing_ok=True)
            row[side] = report.observe(case, b'', native, following=following,
                                       cleanup=cleanup, cwd=root, ready=ready,
                                       following_ready=following_ready)
            row[side]['files'] = {
                name: list((root / name).read_bytes())
                for name in ('Alpha.txt', 'alpha.txt') if (root / name).exists()
            }
        fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored', 'files')
        row['differences'] = [field for field in fields if row['native'][field] != row['rust'][field]]
        assert bytes(row['native']['saved']) == expected, name
        records.append(row)
        output.write_text(json.dumps(records))
        print(name, row['differences'], flush=True)
        if name in fixed_names:
            expected_state = fixed.pop(name)
            for editor in ('native', 'rust'):
                observed = {field: row[editor][field] for field in expected_state}
                assert observed == expected_state, ('fixed fileignorecase', name, editor, expected_state, observed)
assert not any(row['differences'] for row in records)
print(f'fileignorecase: {len(records)} Native/Main PTY pairs matched', flush=True)
assert not fixed, ('unused fixed screen observations', list(fixed))
