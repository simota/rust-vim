#!/usr/bin/env python3
"""コマンド行のUpによる履歴呼出しとDownによる元入力復帰。"""
import importlib.util
import json
from pathlib import Path

SPEC = importlib.util.spec_from_file_location('read_report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
REPORT.OTHER = b'unused\n'
case = ('command-history', REPORT.TEXT, b":set noro\r:echo 'old'\r:echo 'new'\r", b':', False)
following = [b'\x1bOA', b'\x1bOB', b'\x1b', b'\x0c']
native = REPORT.observe(case, b'', True, following=following)
actual = REPORT.observe(case, b'', False, following=following)
differences = [key for key in ['saved', 'source', 'exit', 'restored', 'post', 'acknowledged']
               if native[key] != actual[key]]
for index, (n, a) in enumerate(zip(native['following'], actual['following'])):
    if n['screen'] != a['screen']:
        differences.append(f'following.{index}')
(REPORT.ROOT / 'target/command-arrow-history-pty.json').write_text(json.dumps({
    'vim_version': REPORT.VERSION, 'native': native, 'rust': actual, 'differences': differences}))
for result in [native, actual]:
    assert bytes(result['saved']) == REPORT.TEXT and bytes(result['source']) == REPORT.TEXT
assert native['following'][0]['screen']['rows'][-1] == ":echo 'new'"
assert native['following'][1]['screen']['rows'][-1] == ':'
print(differences, flush=True)
assert not differences

U,D,L=b'\x1bOA',b'\x1bOB',b'\x1bOD'
seed=b':set noro\r:set report=1\r:set report=2\r:set report=1\r'
cases=[
 ('duplicates',seed,b':',[U,U,U,D,D,D,b'\x1b',b'\x0c']),
 ('prefix',seed,b':set re',[U,U,U,D,D,b'\x1b',b'\x0c']),
 ('prefix-suffix',seed,b':set reXYZ',[L,L,L,U,D,b'\x1b',b'\x0c']),
 ('no-match',seed,b':absent',[U,D,b'\x1b',b'\x0c']),
 ('edit-browse',seed,b':',[U,b'0',U,D,b'\x1b',b'\x0c']),
 ('cancel-escape',seed,b':set report=3',[b'\x1b',b':',U,b'\x1b',b'\x0c']),
 ('cancel-interrupt',seed,b':set report=3',[b'\x03',b':',U,b'\x1b',b'\x0c']),
 ('capacity',b':set noro\r:set history=2\r:set report=1\r:set report=2\r:set report=3\r',b':',[U,U,U,D,D,b'\x1b',b'\x0c']),
 ('zero',b':set noro\r:set history=0\r:set report=1\r:set history=2\r',b':',[U,b'\x1b',b'\x0c']),
 ('resize',seed+b':set history=2\r',b':',[U,U,U,b'\x1b',b'\x0c']),
]
for text in [b'foo/bar',b'foo?bar',b'foo\\/bar',b'foo\\?bar']:
 cases.append(('search-'+text.hex(),b':set noro\r',b'/'+text,[b'\x1b',b'?',U,D,b'\x1b',b'\x0c']))

cases +=[
('mapped-ex',b':set noro\r:nnoremap Q :set report=8<CR>\r',b'Q',[b':',U,b'\x1b',b'\x0c']),
('mapped-search',b':set noro\r:nnoremap Q /abc<CR>/next<CR>\r',b'Q',[b'/',U,U,b'\x1b',b'\x0c']),
('duplicate-search',b':set noro\r:nnoremap Q /abc<CR>/last<CR>\r',b'/abc',[b'\r',b'/next\r',b'Q',b'/',U,U,U,b'\x1b',b'\x0c']),
('same-command-resize',seed,b':set history=0 history=2\r:',[U,U,U,b'\x1b',b'\x0c']),
]

cases += [
    ('controls',seed,b':set re',[U,b'\x10',b'\x10',b'\x0e',D,D,b'\x1b',b'\x0c']),
    ('default-query',b':set noro\r',b':set hi?\r',[]),
    ('negative',seed,b':set hi=-1\r',[b':set hi?\r',b':',U,b'\x1b',b'\x0c']),
    ('too-large',seed,b':set hi=10001\r',[b':set hi?\r',b':',U,b'\x1b',b'\x0c']),
    ('resets',seed,b':set hi&vi\r',[b':set hi?\r',b':set hi&vim\r',b':set hi?\r',b':',U,b'\x1b',b'\x0c']),
    ('search-separators',b':set noro\r',b'/next',[b'\x1b',b'/abc',b'\x1b',b'?abc',b'\x1b',b'/',U,U,U,b'\x1b',b'\x0c']),
    ('unicode',b':set noro\r',':界foo'.encode(),[b'\x1b',':界'.encode(),U,D,b'\x1b',b'\x0c']),
]
for label, command in [('info-query-motion',b':set hi?\r'),('info-error-motion',b':set hi=-1\r'),('info-wrap-motion',b'/abc\r')]:
    cases.append((label,b':set noro\r',command,[b'h',b'l',b'j',b'k',b'\x0c']))
cases += [
    ('silent-query',b':set noro\r:nnoremap <silent> Q :set hi?<CR>\r',b'Q',[]),
    ('silent-wrap',b':set noro\r:nnoremap <silent> Q /abc<CR>\r',b'Q',[]),
    ('mapped-wrap',b':set noro\r:nnoremap Q /abc<CR>\r',b'Q',[]),
    ('repeat-wrap',b':set noro\r/abc\r',b'n',[]),
]
cases += [
    ('mapping-boundary',b':set noro\r:cnoremap Q <Up><Up><Up>Z\r',b':Q',[b'\x1b',b'\x0c']),
    ('mapping-boundary-typed',b':set noro\r:cnoremap Q <Up><Up><Up>Z\r',b':Q!',[b'\x1b',b'\x0c']),
    ('mapping-history-disabled',b':set noro\r:set hi=0\r:cnoremap Q <Up>Z\r',b':Q',[b'\x1b',b'\x0c']),
]
observations = []
for label, prelude, command, following in cases:
    current = (label, REPORT.TEXT, prelude, command, False)
    native = REPORT.observe(current, b'', True, following=following)
    actual = REPORT.observe(current, b'', False, following=following)
    differences = [key for key in ['saved','source','exit','restored','post','acknowledged'] if native[key] != actual[key]]
    for index, (n, a) in enumerate(zip(native['following'],actual['following'])):
        if n['screen'] != a['screen']: differences.append(f'following.{index}')
    observations.append({'label':label,'native':native,'rust':actual,'differences':differences})
    (REPORT.ROOT/'target/command-history-cases-pty.json').write_text(json.dumps({'vim_version':REPORT.VERSION,'observations':observations}))
    for result in [native,actual]:
        assert bytes(result['saved']) == REPORT.TEXT and bytes(result['source']) == REPORT.TEXT
    print(label,differences,flush=True)
assert len(observations) == 35
assert not any(row['differences'] for row in observations), [(row['label'],row['differences']) for row in observations if row['differences']]
print('Command history: original1 and 35 Main/Native PTY pairs matched',flush=True)
