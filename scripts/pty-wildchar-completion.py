#!/usr/bin/env python3
"""wildchar/wildcharmの実入力とmapping右辺を固定Big Vimと比較する。"""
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
output = Path(os.environ.get('RV_WILDCHAR_COMPLETION_PTY_OBSERVATIONS', 'target/wildchar-completion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({
    'path': str(reference), 'sha': hashlib.sha256(reference.read_bytes()).hexdigest(), 'version': version,
}))
cases = [
    ('default', b'', b':se', [b'\t', b'\t']),
    ('typed-wc', b':set wc=90\r', b':wr', [b'Z']),
    ('tab-after-wc-change', b':set wc=90\r', b':wr', [b'\t']),
    ('typed-cycle', b':set wc=90\r', b':se', [b'Z', b'Z']),
    ('generated-wc', b':set wc=90\r:cnoremap x Z\r', b':wr', [b'x']),
    ('generated-wcm', b':set wc=90 wcm=90\r:cnoremap x Z\r', b':wr', [b'x']),
    ('typed-wcm', b':set wcm=90\r', b':wr', [b'Z']),
    ('quoted-wc', b':set wc=90\r', b':wr', [b'\x16Z']),
    ('escape-cycle', b':set wc=27\r', b':se', [b'\x1b']),
    ('f1', b':set wc=<F1>\r', b':wr', [b'\x1bOP']),
    ('shift-tab', b':set wc=<S-Tab>\r', b':se', [b'\x1b[Z']),
    ('generated-active-wc', b':set wc=90\r:cnoremap x Z\r', b':se', [b'Z', b'x']),
    ('generated-active-wcm', b':set wc=90 wcm=90\r:cnoremap x Z\r', b':se', [b'Z', b'x']),
    ('unavailable', b':set wc=90\r', b':unobtainable ', [b'Z']),
    ('literal', b':set wc=90\r', b':s/a', [b'Z']),
    ('literal-f1', b':set wc=<F1>\r', b':s/a', [b'\x1bOP']),
    ('control-a', b':set wc=1\r', b':wr', [b'\x01']),
    ('control-r', b':set wc=18\r', b':wr', [b'\x12']),
    ('control-v', b':set wc=22\r', b':wr', [b'\x16']),
    ('control-q', b':set wc=17\r', b':wr', [b'\x11']),
    ('control-h', b':set wc=8\r', b':wr', [b'\x08']),
    ('nul', b':set wc=-22783\r', b':wr', [b'\x00']),
    ('enter', b':set wc=13\r', b':"q', [b'\r']),
    ('generated-escape', b':set wcm=27\r:cnoremap x <Esc>\r', b':"q', [b'x']),
    ('rhs-basic', b':set wc=90\r', b':cnoremap x ', [b'Z']),
    ('rhs-attributes', b':set wc=90\r', b':cnoremap <buffer> <silent> x ', [b'Z']),
    ('rhs-nonempty', b':set wc=90\r', b':cno x one', [b'Z']),
    ('rhs-bang', b':set wc=90\r', b':map! x ', [b'Z']),
    ('termcap-direct-does-not-load', b':set t_k1=\r:set wc=<t_k1>\r',
     b':set wc?\r', [b':wr', b'\t']),
    ('termcap-star-loads-input-code', b':set t_k1=\r:set wc=<*t_k1>\r',
     b':wr', [b'\x1bOP']),
    ('termcap-star-restored-input-query', b':set t_ku=\r:set wc=<*t_ku>\r', b':set t_ku?\r', []),
    ('termcap-star-missing-wildchar', b'', b':set wc=<*t_zz>\r', [b':set wc?\r']),
    ('termcap-star-missing-wildcharm', b':set wcm=19\r',
     b':set wcm=<*t_zz> nu | set sw=7\r', [b':set wcm?\r', b':set sw?\r', b':set nu?\r']),
    ('termcap-star-missing-silent', b':set wcm=19\r',
     b':silent set wcm=<*t_zz> nu | set sw=7\r', [b':set wcm?\r', b':set sw?\r', b':set nu?\r']),
    ('termcap-star-missing-silent-bang', b':set wcm=19\r',
     b':silent! set wcm=<*t_zz> nu | set sw=7\r', [b':set wcm?\r', b':set sw?\r', b':set nu?\r']),
    ('termcap-star-with-installed-code', b':set t_zz=QQ\r:set wc=<*t_zz>\r',
     b':wr', [b'QQ']),
]

rows = []
for name, prelude, command, following in cases:
    row = {'name': name, 'prelude': list(prelude), 'command': list(command), 'following_keys': [list(keys) for keys in following]}
    following = following + [b'\x1b\x0c']
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe((name, b'alpha\nnext\nlast\n', prelude, command, False), b'', native,
                                  following=following, settle_command_escape=False,
                                  following_ready={b'\x1b': lambda screen: screen['rows'][-1].startswith(':set')}
                                  if name == 'escape-cycle' else None, cleanup=b':cmapclear\r')
        output.write_text(json.dumps(rows + [row]))
    row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored']
                          if row['native'][key] != row['rust'][key]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(name, row['differences'], flush=True)
    for side in ['native', 'rust']:
        assert row[side]['source'] == row[side]['saved'] == list(b'alpha\nnext\nlast\n')
        assert row[side]['exit'] == 0 and row[side]['restored']
assert len(rows) == 36 and not any(row['differences'] for row in rows)
