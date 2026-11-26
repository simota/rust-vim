#!/usr/bin/env python3
"""ファイル種別による :read と :edit の診断画面、継続、保存を比較する。"""
import importlib.util
import json
import os
from pathlib import Path
import tempfile

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
original = b'alpha\nnext\nlast\n'
output = Path(os.environ.get('RV_READ_DIAGNOSTICS_OBSERVATIONS', 'target/read-diagnostics-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('file-read-diagnostics-native.json').read_text(encoding='utf-8'))
rows = []

with tempfile.TemporaryDirectory(prefix='rv-file-read-diagnostics-') as directory:
    root = Path(directory)
    (root / 'regular').write_bytes(b'other\n')
    (root / 'directory').mkdir()
    (root / 'character').symlink_to('/dev/null')
    (root / os.fsdecode(b'raw-dir\xff')).mkdir()
    (root / os.fsdecode(b'raw-dev\xff')).symlink_to('/dev/null')
    paths = (b'character', b'/dev/null', b'missing/', b'regular/', b'directory/missing/',
             b'directory', b'missing', b'raw-dir\t', b'raw-dev\t')
    cases = [(mode + b'read ' + path, original)
             for mode in (b'', b'silent ', b'silent! ') for path in paths]
    cases += [(mode + b'edit ' + path, b'')
              for mode in (b'', b'silent ') for path in paths if path != b'missing']
    cases += [(b'print|read ' + path, original) for path in (b'character', b'missing/', b'raw-dir\t')]
    cases += [(b'read ++edit ++ff=dos ' + path, original) for path in (b'character', b'missing/')]
    for command, saved in cases:
        def ready(screen):
            lines = screen['rows']
            if any(line.endswith('通常ファイルではありません') for line in lines):
                return True
            if saved == b'':
                return lines[0].strip() == '1'
            if command.startswith(b'silent! '):
                return lines[0].lstrip().startswith('1 alpha')
            return any("E484: Can't open file " in line for line in lines)

        row = {'name': command.decode(), 'expected_saved': list(saved)}
        for side, native in [('native', True), ('rust', False)]:
            row[side] = report.observe(
                (row['name'], original, b'', b':' + command + b'|set nu\r', False),
                b'', native, following=[b':set nu?\r'], ready=ready,
                settle_command_escape=False, cwd=root,
            )
        row['differences'] = [
            key for key in ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
            if row['native'][key] != row['rust'][key]
        ]
        for side in ('native', 'rust'):
            if row[side]['saved'] != row['expected_saved']:
                row['differences'].append(side + '_expected_saved')
        rows.append(row)
        output.write_text(json.dumps(rows))
        print(row['name'], row['differences'], flush=True)
        expected = fixed.pop(row['name'])
        for editor in ('native', 'rust'):
            state = {field: row[editor][field] for field in ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')}
            assert state == expected, ('fixed file-read-diagnostics', row['name'], editor, expected, state)

assert len(rows) == 48 and not any(row['differences'] for row in rows)
assert not fixed, ('unused fixed terminal observations', list(fixed))
