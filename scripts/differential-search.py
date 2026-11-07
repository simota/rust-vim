#!/usr/bin/env python3
"""同期検索を実入力から本文・cursor・全register/markでVim 8.2へ照合する。"""
import json
from pathlib import Path
import subprocess
import tempfile
from differential import vim_state

assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
marks = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>'
cases = []
for initial, pattern in [('foo xx foo\n  foo\nlast foo', 'foo'), ('日本 xx 日本\n  日本\n末 日本', '日本'), ('', '^$')]:
    for prefix in ['', 'j$', 'G$']:
        for query in ['/'+pattern+'\r', '?'+pattern+'\r', '/'+pattern+'\rn', '/'+pattern+'\rN',
                      '?'+pattern+'\rn', '?'+pattern+'\rN', '2/'+pattern+'\r', '/'+pattern+'\r2n',
                      '/missing\r', r'/\('+'\r']:
            cases.append((initial,prefix+query))
for command in ['d/foo\r','c/foo\rX\x1b','y/foo\r','d?foo\r','c?foo\rX\x1b','y?foo\r',
                '/foo\rdn','/foo\rdN','2d/foo\r','d2/foo\r','d/foo\ru','d/foo\ru\x12',
                'd/foo\r.','c/foo\rX\x1b.','/foo\rdn.','v/foo\rd','v?foo\ry',
                'V/foo\rd','/foo\r/foo\x1b','/foo\r?missing\x03n','d/foo\x1bx',
                '/foo\r/\r','?foo\r?\r','/foo\r/foX\x08o\r',
                'qq/foo\rq@q','qqd/foo\rq@q','/foo\rvnd',
                ':set nows\r2/foo\r',':set nows\r?foo\r',':set ic\r/FOO\r',
                ':set ic scs\r/Foo\r',':set ic scs\r/foo\r',
                '/foo\r:write nowhere/invalid\rN']:
    cases.append(('foo xx foo\n  foo\nlast foo',command))
for initial, keys in [('aaa','/aa\rn'),('abc','/$\rn'),('abc\ndef','/^\rnN'),
                      ('a b\nc\nend',r'/a\|b\n\zsc'+'\r'),
                      ('a?b\nx\na?b',r'?a\?b'+'\r'),
                      ('a/b\nx\na/b',r'/a\/b'+'\r')]:
    cases.append((initial,keys))
for prefix in ['', 'G$']:
    for query in ['/foo/e\r', '/foo/e\rnN', '/foo/e+1\rnN', '/foo/s+1\rnnN',
                  '/foo/b-1\rn', '/foo/+1\rn', '/foo/-1\rn', '/foo/+0\rn',
                  '/foo/999\r', 'd/foo/e\r', 'd/foo/+1\r', 'y/foo/e\r',
                  '/foo/;/last\r', '/foo/;?last\r', '/foo/;/missing\r', '/foo/;bad\r',
                  '/foo/e\r/\r', '/foo/e\r//\rn', '/foo/eignored\rn']:
        cases.append(('foo xx foo\n  foo\nlast foo',prefix+query))
cases += [('hit\nother\nhit\nlast', ':/hit/+1y a\rn'),
          ('foo xx foo\nlast foo', '/foo/e\r://y a\rn')]
cases += [('abcdef\nsecond', keys) for keys in [
    r'vll/\%Vb'+'\r\x1b', r'V/\%Vd'+'\r\x1b', 'V\x1b'+r'/\%Vd'+'\r',
    'vlll\x1b0'+r'/\%Vc'+'\r']]
cases.append(('a foo b bar c foo d bar', 'd/foo\r/bar\r.'))
# 先頭近くの一致のために全一致を蓄積すると、この実入力が期限内に終わらない。
cases.append(('a' * 1_000_000, '/.\r'))
cases.append(('a' * 1_000_000, '$/.\r'))
for text in ['a\u0301b a\u0301', 'a\u0301a\u0301', 'a\u0301', 'لاx لا']:
    for query in ['/.\r', r'/a\|.' + '\r', r'/\(.\)\1' + '\r',
                  r'd/a\|.' + '\r', r'/a\|.' + '\rn', r'v/a\|.' + '\ry']:
        cases.append((text, query))
# Native literal optimization can report an end inside a scalar or past EOL.
for text, pattern in [('ẞ ẞ', 'ß'), ('S\nS', 'ſ'), ('k\nk', 'K'),
                      ('Åx Åx', 'Åx'), ('K k', 'k'), ('ſ s', 's')]:
    for query in ['/' + pattern + r'\c' + '\r',
                  '/' + pattern + r'\c/e' + '\rnN',
                  '?' + pattern + r'\c' + '\rnN',
                  '/' + pattern + r'\c' + '\rnN']:
        cases.append((text, query))
# SEARCH_END excludes the whole scalar at the starting column.
for text, pattern in [('日日', '日'), ('ẞ ẞ', r'ß\c'), ('ẞ́ ẞ́', r'ß\c')]:
    for prefix in ['', 'G$']:
        for query in ['/' + pattern + '/e\r', '/' + pattern + '/e\rnN',
                      '?' + pattern + '?e\rnN', '/' + pattern + '/e+1\rnN']:
            cases.append((text, prefix + query))
for index,(initial,keys) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-search-') as directory:
        root=Path(directory)
        expected=vim_state(initial,keys,root,observed_registers='.:/%#',observed_marks=marks)
        source=root/'vim-input'
        expected_file=source.read_bytes()
        source.write_text(initial+ ('\n' if initial else ''))
        key_file=root/'keys';key_file.write_text(keys)
        actual=json.loads(subprocess.check_output(['target/debug/examples/ex-driver',str(source),str(key_file)],text=True,timeout=10))
        if actual!=expected or source.read_bytes()!=expected_file:
            failure={'case':index,'initial':initial,'keys':keys,'vim':expected,'rust':actual}
            Path('/tmp/rust-vim-normal-search-failure.json').write_text(json.dumps(failure,ensure_ascii=False,indent=2))
            raise AssertionError(failure)
print(f'Normal search: {len(cases)} complete states and unchanged file bytes matched Vim 8.2')
