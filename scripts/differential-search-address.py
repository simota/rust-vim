#!/usr/bin/env python3
"""Exの検索アドレスを本文・全レジスタ・マーク・保存バイトで照合する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile
from differential import vim_state

marks = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>'
prefix = 'j$mamAG$mbggjj'
cases = []
for initial, word in [('hit\na\nb\na/b\nHIT\nhit', 'hit'), ('日本\nx\n日本\n末\n日本', '日本'), ('', '^$')]:
    for span in [f'/{word}/', f'?{word}?', f'1;/{word}/', f'1,/{word}/',
                 f'?{word}?;/{word}/', f'/{word}/-1', '/missing/', r'/\(/']:
        for operation in ['y a', 'd', 't0', 'm0']:
            cases.append((initial, prefix + ':' + span + operation + '\r'))
for command in [
    '/hit/y a | //y b', '?hit?y a | ??y b', '/hit/y a | ?missing?y b',
    r'/hit/y a | /\(/y b', '//y a', '??y a', '/hit/t?hit?',
    'set nows | ?a/b?y a', 'set nows | /hit/y a', 'set nows | /hit/d | /hit/d',
    'set ic | /HIT/y a', 'set ic scs | /Hit/y a', 'set ic scs | /hit/y a',
    r'set ic scs | /HIT\c/y a', r'set ic | /HIT\C/y a',
    r'/a\/b/y a', r'/a\nb/y a', r'/a\n\zsb/y a', r'?a\n\zsb?y a',
    r'/\(hit\)\@=/y a', r'/\<hit\>/y a', r'/hi\zst/y a',
    r'/\(h\)it/y a', r'/h.\{-}t/y a', '/hit/unsupported', '/missing/unsupported', '1;/missing/y a',
    '0;/hit/y a', 'set nows | 0;/hit/y a',
    '/hit/+100y a', '/hit/-100y a', '/hit/+100-100y a', '/hit/ +100y a',
    '/hit/+ 2y a', '/hit/2y a',
]:
    cases.append(('hit\na\nb\na/b\nHIT\nhit', prefix + ':' + command + '\r'))
cases += [('a?b\nab\na?b', prefix + ':' + command + '\r')
          for command in [r'?a\?b?y a', '?[?]?y a', '?[?-]?y a', r'?[\?]?y a', r'?\va\?b?y a']]
cases += [('a/b\nx\na/b', prefix + ':/[/]/y a\r')]
cases += [('a b\nc\nend', r'gg:/a\|b\n\zsc/y a' + '\r'),
          ('a b\nc\nend', r'G:?a\|b\n\zsc?y a' + '\r')]
# ファイル名展開へ進む前の範囲確定と、継続での再検索の防止。
for command in ['/hit/r {read}', '?hit?r {read}', '?hit?;/hit/w {out}',
                '/hit/w {out}', '/hit/+1w {out}', '/missing/w {out}',
                r'/\(/w {out}', '/hit/w! {source}', '?hit?;/hit/w $RV_SEARCH_OUT',
                '/hit/r $RV_SEARCH_READ']:
    cases.append(('hit\na\nb\na/b\nHIT\nhit', prefix + ':' + command + '\r'))
for index, (initial, keys_template) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-search-address-') as directory:
        root = Path(directory)
        source = root / 'vim-input'
        read = root / 'read-in'
        output = root / 'copy-out'
        read.write_text('inserted\n')
        os.environ['RV_SEARCH_OUT'] = str(output)
        os.environ['RV_SEARCH_READ'] = str(read)
        keys = keys_template.replace('{read}', str(read)).replace('{out}', str(output)).replace('{source}', str(source))
        expected = vim_state(initial, keys, root, observed_registers='.:/%#', observed_marks=marks)
        expected_source = source.read_bytes()
        expected_output = output.read_bytes() if output.exists() else None
        if output.exists():
            output.unlink()
        source.write_text(initial + ('\n' if initial else ''))
        key_file = root / 'keys'
        key_file.write_text(keys)
        actual = json.loads(subprocess.check_output(['target/debug/examples/ex-driver', str(source), str(key_file)], text=True, timeout=10))
        actual_output = output.read_bytes() if output.exists() else None
        if actual != expected or source.read_bytes() != expected_source or actual_output != expected_output:
            failure = {'case': index, 'initial': initial, 'keys': keys, 'vim': expected, 'rust': actual,
                       'vim_file': list(expected_source), 'rust_file': list(source.read_bytes()),
                       'vim_output': None if expected_output is None else list(expected_output),
                       'rust_output': None if actual_output is None else list(actual_output)}
            Path('/tmp/rust-vim-search-address-failure.json').write_text(json.dumps(failure, ensure_ascii=False, indent=2))
            raise AssertionError(failure)
print(f'Ex search addresses: {len(cases)} complete states and file bytes matched Vim 8.2')
