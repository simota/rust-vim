#!/usr/bin/env python3
"""現在のoption値補完をBig Vim 8.2の実端末画面と比較する。"""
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
output = Path(os.environ.get('RV_OPTION_COMPLETION_PTY_OBSERVATIONS', 'target/option-completion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({
    'path': str(reference), 'sha': hashlib.sha256(reference.read_bytes()).hexdigest(), 'version': version,
}))
cases = [
    ('number', b'', b':set report='),
    ('colon', b'', b':set report:'),
    ('plus', b'', b':set report+='),
    ('multiply', b'', b':set report^='),
    ('minus', b'', b':set report-='),
    ('number-nonempty', b'', b':set report=2'),
    ('boolean', b'', b':set nu='),
    ('unknown', b'', b':set nonexistent='),
    ('boolean-prefix', b'', b':set invreport='),
    ('string', b':set srr=a\\ b\\\\c\\"d\\|e\r', b':set srr='),
    ('empty', b':set shq=\r', b':set shq='),
    ('scope-both', b':setglobal sw=7\r:setlocal sw=5\r', b':set sw='),
    ('scope-local', b':setglobal sw=7\r:setlocal sw=5\r', b':setlocal sw='),
    ('scope-global', b':setglobal sw=7\r:setlocal sw=5\r', b':setglobal sw='),
    ('bar', b'', b':set nu | set report='),
    ('string-middle', b':set srr=a\\ b\\\\c\\"d\\|e\\\x16\t' + '日本語'.encode() + b'\r',
     b':set srr=tail\x1b[D\x1b[D\x1b[D\x1b[D'),
]
rows = []
for name, prelude, command in cases:
    row = {'name': name, 'prelude': list(prelude), 'command': list(command)}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe((name, b'alpha\nnext\nlast\n', prelude, command, False), b'', native,
                                  following=[b'\t', b'\t', b'\x1b\x0c'], settle_command_escape=False)
    row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored']
                          if row['native'][key] != row['rust'][key]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(name, row['differences'], flush=True)
    for side in ['native', 'rust']:
        assert row[side]['source'] == row[side]['saved'] == list(b'alpha\nnext\nlast\n')
        assert row[side]['exit'] == 0 and row[side]['restored']
assert len(rows) == 16 and not any(row['differences'] for row in rows)
