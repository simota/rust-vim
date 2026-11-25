#!/usr/bin/env python3
"""不正な保存先の診断、後続Ex、実ファイルと端末属性を固定Vimと照合する。"""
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
os.environb[b'RV_WRITE_MISSING_RAW'] = b'raw\xff/'
os.environb[b'RV_WRITE_LINK_RAW'] = b'link\xff'
output = Path(os.environ.get('RV_WRITE_OPEN_ERRORS_OBSERVATIONS', 'target/write-open-errors-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)

commands = [prefix + ' missing/' for prefix in
            ('write', 'write!', 'write >>', 'write! >>', 'silent write!', 'silent! write!',
             '1write!', 'wq', 'wq!', '1print|write!', '1print|wq!')]
commands += ['write missing//', 'write! missing/.', 'write regular/', 'write missing-parent/child',
             'write dirlink', 'write! >> dirlink', 'write! dotlink', 'write loop',
             'write >> plainlink', 'write $RV_WRITE_MISSING_RAW', 'silent write $RV_WRITE_MISSING_RAW',
             'write! $RV_WRITE_LINK_RAW', 'silent write! $RV_WRITE_LINK_RAW']
cases = [(command, 80, False) for command in commands]
cases += [('silent write! missing/', 40, False), ('silent wq! missing/', 40, False),
          ('2,1write! missing/', 80, True), ('2,1wq! missing/', 80, True)]
cases = [(command, cols, reversed_range, original) for command, cols, reversed_range in cases]
unicode_body = 'alpha😀\nnext\nlast\n'.encode()
cases += [(command, 80, False, unicode_body) for command in (
    'write ++enc=latin1 missing-parent/child',
    'write! ++enc=latin1 missing-parent/child',
    'write ++enc=latin1 regular/child',
    'write! ++enc=latin1 dirlink',
    'silent write! ++enc=latin1 missing-parent/child',
    'silent! write! ++enc=latin1 missing-parent/child',
)]
rows = []
for command, cols, reversed_range, source in cases:
    row = {'command': command, 'cols': cols}
    for side, native in [('native', True), ('rust', False)]:
        with tempfile.TemporaryDirectory(prefix='rv-file-write-open-') as directory:
            root = Path(directory)
            regular = root / 'regular'
            regular.write_bytes(b'untouched\n')
            links = {b'dirlink': b'missing/', b'dotlink': b'missing/.', b'loop': b'loop',
                     b'plainlink': b'missing', b'link\xff': b'raw\xff/'}
            for name, target in links.items():
                (root / os.fsdecode(name)).symlink_to(os.fsdecode(target))
            expected_names = sorted([b'regular', *links])
            command_keys = (':' + command + '|set nu\r').encode()
            steps = [command_keys, b'y'] if reversed_range else [command_keys]
            def completed(screen):
                return (any('E212:' in line or 'E166:' in line or 'シンボリックリンクが循環しています' in line
                            for line in screen['rows'])
                        or screen['rows'][0].lstrip().startswith('1 alpha'))
            guards = {steps[-1]: completed}
            if reversed_range:
                guards[command_keys] = lambda screen: 'Backwards range given' in screen['rows'][-1]
            def acknowledge(screen):
                return b'\r' if 'Press ENTER' in screen['rows'][-1] else b''
            row[side] = report.observe(
                (command, source, b'', b'gg0', False), b'', native,
                following=[*steps, acknowledge, b':set nu?\r'], following_ready=guards,
                settle_command_escape=False, initial_size=(24, cols), cwd=root,
            )
            row[side]['targets_untouched'] = (
                sorted(os.fsencode(path.name) for path in root.iterdir()) == expected_names
                and regular.read_bytes() == b'untouched\n'
                and all(os.readlink(os.fsencode(root) + b'/' + name) == target for name, target in links.items())
            )
    row['differences'] = [
        field for field in ('following', 'source', 'saved', 'exit', 'restored', 'targets_untouched')
        if row['native'][field] != row['rust'][field]
    ]
    for side in ('native', 'rust'):
        if not row[side]['targets_untouched'] or bytes(row[side]['saved']) != source:
            row['differences'].append(side + '_file_contents')
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(command, cols, row['differences'], flush=True)

assert len(rows) == 34 and not any(row['differences'] for row in rows)
