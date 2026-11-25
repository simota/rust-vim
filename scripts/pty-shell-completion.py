#!/usr/bin/env python3
"""shell補完のPATH順・引用・診断を固定Big Vimと実端末で比較する。"""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import tempfile

reference = Path(os.environ.get('RV_COMPLETION_VIM') or shutil.which('vim')).resolve()
version = subprocess.check_output([str(reference), '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Big version without GUI' in version
spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
report.VIM = str(reference)
output = Path(os.environ.get('RV_SHELL_COMPLETION_PTY_OBSERVATIONS', 'target/shell-completion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({'path':str(reference),'sha':hashlib.sha256(reference.read_bytes()).hexdigest(),'version':version}))
root = Path(__file__).resolve().parents[1]
cases = json.loads((root / 'crates/rust-vim/tests/fixtures/shell_completion_screens.json').read_text())
assert len(cases) == 24
for command in [
    b':r! !rv-',
    b':r!!rv-',
    b':r! ++ff= ! rv-',
    b':r! !rv-alpha rv-',
    b':r! !rv-alpha|rv-',
    b':w! ! rv-',
    b':w !>rv-',
    b':!!rv-',
    b':!  rv-',
    b':! !rv-',
    b':!!  rv-',
    b':!++ignored rv-',
]:
    cases.append(dict(cases[0], name=command.decode(), command=list(command)))
with tempfile.TemporaryDirectory(prefix='rv-shell-completion-fixture-') as directory:
    fixture = Path(directory)
    entries = json.loads((root / 'crates/rust-vim/tests/fixtures/shell_completion_files.json').read_text())
    for name, entry in entries.items():
        path = fixture / os.fsdecode(bytes.fromhex(name))
        if entry['directory']:
            path.mkdir(parents=True, exist_ok=True)
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            if entry['symlink'] is not None:
                path.symlink_to(entry['symlink'])
            else:
                path.write_bytes(bytes(entry['data']))
                path.chmod(entry['mode'] & 0o7777)
    archive = []
    for path in fixture.rglob('*'):
        data = path.read_bytes() if path.is_file() and not path.is_symlink() else None
        archive.append({'relative_bytes':list(os.fsencode(path.relative_to(fixture))), 'mode':path.lstat().st_mode,
                        'directory':path.is_dir(), 'symlink':os.readlink(path) if path.is_symlink() else None,
                        'data':list(data) if data is not None else None,
                        'sha':hashlib.sha256(data).hexdigest() if data is not None else None})
    output.with_suffix('.fixture.json').write_text(json.dumps(archive))
    rows = []
    for original in cases:
        case = {key:original[key] for key in ['name','path','prelude','command']}
        os.environ['PATH'] = case['path'].replace('/tmp/rust-vim-shell-completion-ed700fd/fixture',str(fixture))
        row = {**case,'following_keys':[[9],[9],[27,12]]}
        for side, native in [('native',True),('rust',False)]:
            row[side] = report.observe((case['name'],b'alpha\nnext\nlast\n',bytes(case['prelude']),bytes(case['command']),False), b'',native,
                                      following=[b'\t',b'\t',b'\x1b\x0c'],settle_command_escape=False,cwd=fixture)
            output.write_text(json.dumps(rows+[row]))
        row['differences'] = [key for key in ['post','acknowledged','following','source','saved','exit','restored']
                              if row['native'][key] != row['rust'][key]]
        rows.append(row)
        output.write_text(json.dumps(rows))
        print(case['name'],row['differences'],flush=True)
        for side in ['native','rust']:
            assert row[side]['source'] == row[side]['saved'] == list(b'alpha\nnext\nlast\n')
            assert row[side]['exit'] == 0 and row[side]['restored']
    assert len(rows) == 36 and not any(row['differences'] for row in rows)
