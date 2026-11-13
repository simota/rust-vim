#!/usr/bin/env python3
"""isident要求時表の設定値展開・実edit・診断・編集保存を固定Vimと比較する。"""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
fixtures = root / 'crates/rust-vim/tests/fixtures'
reference = Path(os.environ.get('RV_COMPLETION_VIM') or shutil.which('vim')).resolve()
version = subprocess.check_output([str(reference), '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Big version without GUI' in version
spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.VIM = str(reference)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_IDENTIFIER_EXPANSION_PTY_OBSERVATIONS', 'target/identifier-expansion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({'path':str(reference), 'sha':hashlib.sha256(reference.read_bytes()).hexdigest(), 'version':version}))
corpus = json.loads((fixtures / 'identifier_expansion_native.json').read_text())
indices = sorted(set([base + offset for base in range(0,216,18) for offset in [1,8,11]] + [2,3,4,5,12,13,110,159]))
assert len(indices) == 44
variables = json.loads((fixtures / 'identifier_expansion_variables.json').read_text())
entries = json.loads((fixtures / 'identifier_expansion_files.json').read_text())
text = b'initial\nnext\nlast\n'

def settle(screen):
    return b'\r' if 'Press ENTER' in screen['rows'][-1] else b''

with tempfile.TemporaryDirectory(prefix='rv-identifier-expansion-fixture-') as directory:
    fixture = Path(directory)
    for name, entry in entries.items():
        path = fixture / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(bytes(entry['data']))
        path.chmod(entry['mode'] & 0o7777)
    output.with_suffix('.fixture.json').write_text(json.dumps(entries))
    rows = []
    for index in indices:
        case = corpus[index]
        escaped = ''.join('\\' + char if char in ' |"' else char for char in case['input']).encode()
        prelude = (':set isident=' + case['isident'] + '\r').encode()
        command = b':set shell=' + escaped + b'\r'
        following = [b':set shell?\r', settle, b':set shell=/bin/sh\r', b':edit! ' + escaped + b'\r', settle, b'\x0c', b'ggIPTY \x1b\x0c']
        row = {'index':index, 'isident':case['isident'], 'input':case['input'], 'prelude':list(prelude), 'command':list(command)}
        os.environ.clear()
        os.environ.update({'PATH':'/usr/bin:/bin', 'TERM':'xterm-256color', 'LC_ALL':'C.UTF-8', **variables})
        for side, native in [('native',True),('rust',False)]:
            row[side] = report.observe((f'identifier-expansion-{index}',text,prelude,command,False), b'',native,following=following,cwd=fixture)
            output.write_text(json.dumps(rows+[row]))
        row['differences'] = [key for key in ['post','acknowledged','following','source','saved','exit','restored'] if row['native'][key] != row['rust'][key]]
        expected = text if case['native']['edit']['error'] else b'\n'.join(bytes(line) for line in case['native']['edit']['body']) + b'\n'
        for side in ['native','rust']:
            assert row[side]['source'] == list(text)
            assert row[side]['saved'] == list(b'PTY ' + expected), (index,side,row[side]['saved'],list(b'PTY ' + expected))
            assert row[side]['exit'] == 0 and row[side]['restored']
        rows.append(row)
        output.write_text(json.dumps(rows))
        print(index,row['differences'],flush=True)
    assert len(rows) == 44 and not any(row['differences'] for row in rows)
