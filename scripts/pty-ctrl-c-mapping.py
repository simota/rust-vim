#!/usr/bin/env python3
"""Ctrl-C開始mappingがあるreadの割込例外・mode/設定遷移を比較する。"""
import importlib.util
import json
from pathlib import Path
import re

SPEC = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
REPORT.OTHER = b'unused\n'
fixtures = [
    ('normal', b':nmap <C-C> x\r', b'l', b'', b'acdef\nnext\nlast\n'),
    ('local', b':nmap <buffer> <C-C> x\r', b'l', b'', b'acdef\nnext\nlast\n'),
    ('insert', b':imap <C-C> Q\ri', b'Z', b'\x1b', b'ZQabcdef\nnext\nlast\n'),
    ('visual', b':vmap <C-C> d\rv', b'l', b'', b'cdef\nnext\nlast\n'),
    ('operator', b':omap <C-C> $\rd', b'', b'', b'\nnext\nlast\n'),
    ('command', b':cmap <C-C> x\r:foo', b'', b'', REPORT.TEXT),
    ('longer', b':nmap <C-C>x dd\r', b'l', b'x', b'next\nlast\n'),
    ('prefix-miss', b':nmap <C-C>x dd\r', b'', b'j', REPORT.TEXT),
    ('unmapped', b':nmap <C-C> x\r:nunmap <C-C>\r', b'x', b'x', REPORT.TEXT),
    ('other-mode', b':imap <C-C> Q\r', b'x', b'x', REPORT.TEXT),
    ('mode-change', b':nmap <C-C> x\r', b'iZ', b'\x1b', b'Zabcdef\nnext\nlast\n'),
]
observations = []
for code in [b'\x03', b'\x1b[27;5;99~', b'\x1b[27;5;67~', b'\x1b[99;5u', b'\x1b[67;5u']:
    for label, prelude, prefix, suffix, expected in fixtures:
        case = (label + '-' + code.hex(), REPORT.TEXT, b':set noro\r' + prelude, prefix + code + suffix, False)
        following = [b'\x1b', b'\x0c', b'j', b'k']
        native = REPORT.observe(case, b'', True, following=following)
        actual = REPORT.observe(case, b'', False, following=following)
        differences = [key for key in ['saved', 'source', 'exit', 'restored'] if native[key] != actual[key]]
        phases = [(key, native[key], actual[key]) for key in ['post', 'acknowledged']]
        phases += [(f'following.{i}', n['screen'], a['screen'])
                   for i, (n, a) in enumerate(zip(native['following'], actual['following']))]
        normalize = lambda rows: [re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in rows]
        for phase, n, a in phases:
            if n['cursor'] != a['cursor']:
                differences.append(phase + '.cursor')
            if normalize(n['rows']) != normalize(a['rows']):
                differences.append(phase + '.rows')
        observations.append({'label': case[0], 'native': native, 'rust': actual, 'differences': differences})
        (REPORT.ROOT / 'target/ctrl-c-mapping-pty.json').write_text(json.dumps({
            'vim_version': REPORT.VERSION, 'observations': observations}))
        for result in [native, actual]:
            assert bytes(result['saved']) == expected, (case[0], result['native'], result['saved'])
            assert bytes(result['source']) == REPORT.TEXT
            assert len(result['following']) == 4
        print(case[0], differences, flush=True)
assert len(observations) == 55
assert not any(row['differences'] for row in observations), [
    (row['label'], row['differences']) for row in observations if row['differences']]
print('Ctrl-C mappings: 55 Main/Native PTY pairs matched', flush=True)
