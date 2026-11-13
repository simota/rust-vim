#!/usr/bin/env python3
"""isfnameと++option/backtickの補完範囲を固定Big Vimの実入力と比較する。"""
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
os.environ['PATH'] = str(reference.parent) + os.pathsep + os.environ['PATH']
spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_FILENAME_CONTEXT_PTY_OBSERVATIONS', 'target/filename-context-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({'path':str(reference),'sha':hashlib.sha256(reference.read_bytes()).hexdigest(),'version':version}))
cases = [{'name': 'enc-empty', 'prelude': [], 'command': [58, 101, 32, 43, 43, 101, 110, 99, 61]}, {'name': 'enc-prefix', 'prelude': [], 'command': [58, 101, 32, 43, 43, 101, 110, 99, 61, 117, 116]}, {'name': 'enc-complete', 'prelude': [], 'command': [58, 101, 32, 43, 43, 101, 110, 99, 61, 117, 116, 102, 45, 56, 32, 97, 108]}, {'name': 'plus-command', 'prelude': [], 'command': [58, 101, 32, 43, 112, 114, 105, 110, 116]}, {'name': 'plus-command-space', 'prelude': [], 'command': [58, 101, 32, 43, 112, 114, 105, 110, 116, 32, 97, 108]}, {'name': 'default-skip', 'prelude': [], 'command': [58, 101, 32, 111, 108, 100, 101, 114, 32, 33, 97, 108]}, {'name': 'empty-isfname', 'prelude': [58, 115, 101, 116, 32, 105, 115, 102, 110, 97, 109, 101, 61, 13], 'command': [58, 101, 32, 111, 108, 100, 101, 114, 32, 33, 97, 108]}, {'name': 'punctuation-isfname', 'prelude': [58, 115, 101, 116, 32, 105, 115, 102, 110, 97, 109, 101, 43, 61, 33, 13], 'command': [58, 101, 32, 111, 108, 100, 101, 114, 32, 33, 97, 108]}, {'name': 'space-isfname', 'prelude': [58, 115, 101, 116, 32, 105, 115, 102, 110, 97, 109, 101, 43, 61, 51, 50, 13], 'command': [58, 101, 32, 111, 108, 100, 101, 114, 32, 33, 97, 108]}, {'name': 'backtick-open', 'prelude': [], 'command': [58, 101, 32, 111, 108, 100, 101, 114, 32, 96, 101, 99, 104, 111, 32, 33, 97, 108]}, {'name': 'backtick-closed', 'prelude': [], 'command': [58, 101, 32, 111, 108, 100, 101, 114, 32, 96, 112, 114, 105, 110, 116, 102, 32, 97, 108, 112, 104, 97, 96]}, {'name': 'read-enc-empty', 'prelude': [], 'command': [58, 114, 32, 43, 43, 101, 110, 99, 61]}, {'name': 'e-vertical-tab', 'prelude': [], 'command': [58, 101, 32, 43, 43, 101, 110, 99, 61, 22, 48, 49, 49, 97, 108]}, {'name': 'w-vertical-tab', 'prelude': [], 'command': [58, 119, 32, 43, 43, 101, 110, 99, 61, 22, 48, 49, 49, 97, 108]}, {'name': 'wq-vertical-tab', 'prelude': [], 'command': [58, 119, 113, 32, 43, 43, 101, 110, 99, 61, 22, 48, 49, 49, 97, 108]}, {'name': 'r-vertical-tab', 'prelude': [], 'command': [58, 114, 32, 43, 43, 101, 110, 99, 61, 22, 48, 49, 49, 97, 108]}, {'name': 'edit-quoted-tab', 'prelude': [], 'command': [58, 101, 32, 43, 43, 101, 110, 99, 61, 22, 48, 48, 57, 97, 108]}, {'name': 'edit-form-feed', 'prelude': [], 'command': [58, 101, 32, 43, 43, 101, 110, 99, 61, 22, 48, 49, 50, 97, 108]}]
with tempfile.TemporaryDirectory(prefix='rv-filename-context-fixture-') as directory:
    fixture = Path(directory)
    entries = json.loads((Path(__file__).resolve().parents[1] / 'crates/rust-vim/tests/fixtures/filename_context_files.json').read_text())
    for name, entry in entries.items():
        path = fixture / os.fsdecode(bytes.fromhex(name))
        if entry['directory']:
            path.mkdir(parents=True, exist_ok=True)
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(bytes(entry['data']))
    archive = []
    for path in fixture.rglob('*'):
        data = path.read_bytes() if path.is_file() else None
        archive.append({'relative_bytes':list(os.fsencode(path.relative_to(fixture))), 'mode':path.stat().st_mode,
                        'directory':path.is_dir(), 'data':list(data) if data is not None else None,
                        'sha':hashlib.sha256(data).hexdigest() if data is not None else None})
    output.with_suffix('.fixture.json').write_text(json.dumps(archive))
    rows = []
    for case in cases:
        prelude, command = bytes(case['prelude']), bytes(case['command'])
        row = {**case, 'following_keys':[[9],[9],[27,12]]}
        for side, native in [('native',True),('rust',False)]:
            row[side] = report.observe((case['name'],b'alpha\nnext\nlast\n',prelude,command,False), b'',native,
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
    assert len(rows) == 18 and not any(row['differences'] for row in rows)
