#!/usr/bin/env python3
"""数値引用と既読MOK/CSI-uをBig Vim 8.2の実端末画面と比較する。"""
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
output = Path(os.environ.get('RV_LITERAL_PROTOCOL_PTY_OBSERVATIONS', 'target/literal-protocol-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({
    'path': str(reference), 'sha': hashlib.sha256(reference.read_bytes()).hexdigest(), 'version': version,
}))
cases = [
    ('decimal', b'', b':"q\x16065', [b'\x03\x0c']),
    ('raw-f1', b'', b':"q\x16\x1bOP', [b'\x03\x0c']),
    ('unicode', b'', b':"q\x16\xc3\xa9', [b'\x03\x0c']),
    ('mok-control-a', b'', b':"q\x16\x1b[27;5;97~', [b'\x03\x0c']),
    ('csi-u-control-a', b'', b':"q\x16\x1b[97;5u', [b'\x03\x0c']),
    ('ctrl-a', b'', b':"q\x16\x1b[27;5;97~', [b'\x03\x0c']),
    ('shift-a', b'', b':"q\x16\x1b[65;2u', [b'\x03\x0c']),
    ('alt-a', b'', b':"q\x16\x1b[97;3u', [b'\x03\x0c']),
    ('ctrl-del', b'', b':"q\x16\x1b[127;5u', [b'\x03\x0c']),
    ('ctrl-six', b'', b':"q\x16\x1b[54;5u', [b'\x03\x0c']),
    ('nul', b'', b':"q\x16\x1b[0;1u', [b'\x03\x0c']),
    ('u100', b'', b':"q\x16\x1b[256;1u', [b'\x03\x0c']),
    ('surrogate', b'', b':"q\x16\x1b[55296;1u', [b'\x03\x0c']),
    ('above-unicode', b'', b':"q\x16\x1b[1114112;1u', [b'\x03\x0c']),
    ('signed', b'', b':"q\x16\x1b[4294967295;1u', [b'\x03\x0c']),
    ('utf8-csi', b'', b':"q\x16\xc2\x9b97;5u', [b'\x03\x0c']),
    ('numeric-end', b'', b':"q\x166\x1b[97;5u', [b'\x03\x0c']),
    ('empty-arg', b'', b':"q\x16\x1b[;u', [b'\x03\x0c']),
    ('raw-arrow', b'', b':"q\x16\x1b[A', [b'\x03\x0c']),
    ('signed-wild', b':set wc=-1\r', b':se\x166\x1b[4294967295;1u', [b'\x03\x0c']),
    ('shift-quote', b':cnoremap <F2> <C-S-V>\r', b':"q\x1bOQ\x1b[97;5u', [b'\x03\x0c']),
    ('split-protocol', b'', b':"q\x16\x1b[97;', [b'5u', b'\x03\x0c']),
    ('signed-terminator', b'', b':"q\x166\x1b[4294967295;1u', [b'\x03\x0c']),
    ('negative-two-wild', b':set wc=-2\r', b':se\x166\x1b[4294967294;1u', [b'\x03\x0c']),
    ('negative-two-ordinary', b'', b':"q\x166\x1b[4294967294;1u', [b'\x03\x0c']),
    ('high-negative', b'', b':"q\x166\x1b[4294889109;1u', [b'\x03\x0c']),
    ('legacy-terminator', b'', b':"q\x166\x1b[1114112;1u', [b'\x03\x0c']),
    ('negative-two-wcm', b':set wcm=-2\r', b':se\x1632\x1b[4294967294;1u', [b'\x03\x0c']),
    ('high-negative-wcm', b':set wcm=-78187\r', b':se\x1632\x1b[4294889109;1u', [b'\x03\x0c']),
    ('legacy-wcm', b':set wcm=1114112\r', b':se\x1632\x1b[1114112;1u', [b'\x03\x0c']),
    ('zero-terminator', b'', b':"q\x166\x1b[0;1u', [b'\x03\x0c']),
    ('zero-wcm-terminator', b':set wcm=-22783\r', b':se\x1632\x1b[0;1u', [b'\x03\x0c']),
]

rows = []
for name, prelude, command, following in cases:
    row = {'name': name, 'prelude': list(prelude), 'command': list(command), 'following_keys': [list(keys) for keys in following]}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe((name, b'alpha\nnext\nlast\n', prelude, command, False), b'', native,
                                  following=following)
        output.write_text(json.dumps(rows + [row]))
    row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored']
                          if row['native'][key] != row['rust'][key]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(name, row['differences'], flush=True)
    for side in ['native', 'rust']:
        assert row[side]['source'] == row[side]['saved'] == list(b'alpha\nnext\nlast\n')
        assert row[side]['exit'] == 0 and row[side]['restored']
assert len(rows) == 32 and not any(row['differences'] for row in rows)
