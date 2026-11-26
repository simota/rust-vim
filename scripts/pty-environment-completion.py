#!/usr/bin/env python3
"""環境変数名補完の候補・文脈・UTF-8入力を固定Big Vimと実端末で比較する。"""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import re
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
output = Path(os.environ.get('RV_ENV_COMPLETION_PTY_OBSERVATIONS', 'target/environment-completion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({'path':str(reference),'sha':hashlib.sha256(reference.read_bytes()).hexdigest(),'version':version}))
root = Path(__file__).resolve().parents[1]
fixtures = root / 'crates/rust-vim/tests/fixtures'
cases = [(case, 'default') for case in json.loads((fixtures / 'environment_completion_screens.json').read_text())]
cases += [(case, 'identifier') for case in json.loads((fixtures / 'environment_micro_screens.json').read_text())]
variables = {profile: json.loads((fixtures / filename).read_text()) for profile, filename in [
    ('default', 'environment_completion_variables.json'), ('identifier', 'environment_identifier_variables.json')]}
assert len(cases) == 26
# Vimは補完中の「...」を出し、コマンド行の再描画後にカーソルを戻す。
native_tab_finished = re.compile(rb'\.\.\..*?\x1b\[\?25h', re.DOTALL)
with tempfile.TemporaryDirectory(prefix='rv-environment-completion-fixture-') as directory:
    fixture = Path(directory)
    entries = json.loads((fixtures / 'environment_completion_files.json').read_text())
    for name, entry in entries.items():
        path = fixture / name
        if entry['directory']:
            path.mkdir(parents=True, exist_ok=True)
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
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
    for original, profile in cases:
        case = {key:original[key] for key in ['name','prelude','command']}
        os.environ.clear()
        os.environ.update({'PATH':'/usr/bin:/bin', 'TERM':'xterm-256color', 'LC_ALL':'C.UTF-8', **variables[profile]})
        row = {**case, 'environment_profile':profile, 'following_keys':[[9],[9],[27,12]]}
        for side, native in [('native',True),('rust',False)]:
            row[side] = report.observe((case['name'],b'alpha\nnext\nlast\n',bytes(case['prelude']),bytes(case['command']),False), b'',native,
                                      following=[b'\t',b'\t',b'\x1b\x0c'],settle_command_escape=False,cwd=fixture,
                                      following_markers={0:native_tab_finished,1:native_tab_finished} if native else None)
            output.write_text(json.dumps(rows+[row]))
        row['differences'] = [key for key in ['post','acknowledged','following','source','saved','exit','restored']
                              if row['native'][key] != row['rust'][key]]
        rows.append(row)
        output.write_text(json.dumps(rows))
        print(case['name'],row['differences'],flush=True)
        for side in ['native','rust']:
            assert row[side]['source'] == row[side]['saved'] == list(b'alpha\nnext\nlast\n')
            assert row[side]['exit'] == 0 and row[side]['restored']
    assert len(rows) == 26 and not any(row['differences'] for row in rows)
