#!/usr/bin/env python3
"""端末コード名のTab補完を固定Big Vimの画面・cursor・保存byteと照合する。"""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess

reference = Path(os.environ.get('RV_COMPLETION_VIM') or shutil.which('vim')).resolve()
version = subprocess.check_output([str(reference), '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Big version without GUI' in version
os.environ['PATH'] = str(reference.parent) + os.pathsep + os.environ['PATH']
spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_TERMINAL_NAME_COMPLETION_OBSERVATIONS', 'target/terminal-name-completion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({
    'path': str(reference), 'sha': hashlib.sha256(reference.read_bytes()).hexdigest(), 'version': version,
}))
cases = [
    ('partial', b':set t_zz=ABC\r', b':set t_z'),
    ('exact', b':set t_zz=ABC\r', b':set t_zz'),
    ('bracket', b':set t_zz=ABC\r', b':set <t_z'),
    ('mixed', b':set t_xy=XYZ\r', b':set t_x'),
    ('bracket-key', b'', b':set <U'),
    ('catalog-order', b'', b':set t_A'),
    ('local', b':set t_zz=ABC\r', b':setlocal t_z'),
    ('global', b':set t_zz=ABC\r', b':setglobal t_z'),
    ('sorted', b':set t_zz=ABC t_za=AAA\r', b':set t_z'),
    ('empty', b':set t_zz=ABC\r:set t_zz=\r', b':set t_z'),
    ('ignorecase', b':set t_zz=ABC ic\r', b':set t_z'),
    ('smartcase', b':set t_zz=ABC ic scs\r', b':set t_Z'),
    ('boolean-prefix', b':set t_zz=ABC\r', b':set not_z'),
    ('inverse-prefix', b':set t_zz=ABC\r', b':set invt_z'),
    ('value', b':set t_zz=ABC\r', b':set t_zz='),
    ('middle', b':set t_zz=ABC\r', b':set t_ztail\x1b[D\x1b[D\x1b[D\x1b[D'),
    ('profile', b'', b':set t_k'),
    ('bracket-profile', b'', b':set <t_k'),
    ('key-name-case', b'', b':set <up'),
]
rows = []
for name, prelude, command in cases:
    row = {'name': name, 'prelude': list(prelude), 'command': list(command)}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe((name, b'alpha\nnext\nlast\n', prelude, command, False), b'', native,
                                  following=[b'\t', b'\t', b'\x1b\x0c'], settle_command_escape=False)
        output.write_text(json.dumps(rows + [row]))
    row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored']
                          if row['native'][key] != row['rust'][key]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(name, row['differences'], flush=True)
    for side in ['native', 'rust']:
        assert row[side]['source'] == row[side]['saved'] == list(b'alpha\nnext\nlast\n')
        assert row[side]['exit'] == 0 and row[side]['restored']
assert len(rows) == 19 and not any(row['differences'] for row in rows)
