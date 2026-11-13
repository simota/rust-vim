#!/usr/bin/env python3
"""マッピング左辺の候補巡回・引用・候補なし時の実入力を固定Big Vimと比較する。"""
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
output = Path(os.environ.get('RV_MAPPING_COMPLETION_PTY_OBSERVATIONS', 'target/mapping-completion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({
    'path': str(reference), 'sha': hashlib.sha256(reference.read_bytes()).hexdigest(), 'version': version,
}))
setup = (b':nmap zNormal noop\r:imap zInsert noop\r:cmap zCommand noop\r'
         b':xmap zVisual noop\r:smap zSelect noop\r:omap zOperator noop\r'
         b':nmap <buffer> zBuffer noop\r:imap <buffer> zBufferInsert noop\r')
cases = [
    ('all-modes-cycle', setup, b':nmap z', [b'\t', b'\t', b'\x10', b'\x0e']),
    ('buffer', setup, b':nmap <buffer> z', [b'\t', b'\t', b'\t']),
    ('adjacent-attributes', setup, b':nmap <silent><buffer>z', [b'\t', b'\t']),
    ('attribute-candidates', b'', b':nmap <s', [b'\t', b'\t', b'\t', b'\t']),
    ('empty-lhs', b'', b':nmap ', [b'\t', b'\t']),
    ('missing', setup, b':nmap missing', [b'\t', b'\t']),
    ('rhs', setup, b':nmap zNormal rhs', [b'\t']),
    ('forced-mode', setup, b':nmap! z', [b'\t']),
    ('forced-noremap', setup, b':noremap! z', [b'\t']),
    ('forced-map', setup, b':map! z', [b'\t', b'\t']),
    ('backwards', setup, b':nmap z', [b'\x1b[Z', b'\x1b[Z']),
    ('suffix', setup, b':nmap zXYZ\x1b[D\x1b[D\x1b[D', [b'\t', b'\t']),
    ('quoted-space', b':nmap a<Space>b noop\r', b':nmap a', [b'\t', b'\t']),
    ('quoted-tab', b':nmap a<Tab>b noop\r', b':nmap a', [b'\t', b'\t']),
    ('literal-less-than', b':nmap <lt> noop\r', b':nmap ', [b'\t', b'\t']),
    ('control-alias', b':nmap <C-A> noop\r', b':nmap <C-', [b'\t', b'\t']),
    ('function-key', b':nmap <F1> noop\r', b':nmap <F', [b'\t', b'\t']),
    ('empty-nul-candidate', b':nmap <Nul> noop\r', b':nmap ', [b'\t', b'\t']),
    ('unicode', ':nmap 日本語 noop\r'.encode(), ':nmap 日'.encode(), [b'\t', b'\t']),
]
for command in ['unmap', 'nunmap', 'vunmap', 'xunmap', 'sunmap', 'ounmap', 'iunmap', 'cunmap', 'unmap!']:
    cases.append((command, setup, (':' + command + ' z').encode(), [b'\t', b'\t']))
regex_setup = b':nmap a.c noop\r:nmap abc noop\r:nmap axc noop\r:nmap Alpha noop\r'
for name, option, prefix in [
    ('star', b'', b'a*'), ('question', b'', b'a?c'), ('dot', b'', b'a.c'),
    ('class', b'', b'a[bx]c'), ('ignore-case', b':set ic\r', b'a'),
    ('smart-case', b':set ic scs\r', b'A'), ('trailing-backslash', b'', b'a\\'),
]:
    cases.append((name, regex_setup + option, b':nmap ' + prefix, [b'\t', b'\t']))
for name, prefix in [
    ('descending-range', b':nmap [z-a]'),
    ('nested-repeat', b':nmap a**'),
    ('unclosed-class', b':nmap a['),
]:
    cases.append((name, b':nmap abc noop\r', prefix, [b'\t']))
assert len(cases) == 38
rows = []
for name, prelude, command, following in cases:
    row = {'name': name, 'prelude': list(prelude), 'command': list(command), 'following_keys': [list(keys) for keys in following]}
    following = following + [b'\x1b\x0c']
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe((name, b'alpha\nnext\nlast\n', prelude, command, False), b'', native,
                                  following=following, settle_command_escape=False, cleanup=b':cmapclear\r')
        output.write_text(json.dumps(rows + [row]))
    row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored']
                          if row['native'][key] != row['rust'][key]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(name, row['differences'], flush=True)
    for side in ['native', 'rust']:
        assert row[side]['source'] == row[side]['saved'] == list(b'alpha\nnext\nlast\n')
        assert row[side]['exit'] == 0 and row[side]['restored']
assert len(rows) == 38 and not any(row['differences'] for row in rows)
