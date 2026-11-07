#!/usr/bin/env python3
"""非線形検索の共有ステップ・捕捉・アサーションをNativeへ照合する。"""
import json
import os
import re
from pathlib import Path
import subprocess
import tempfile

vim = os.environ.get('RV_REGEX_VIM', 'vim')
vim_version = subprocess.check_output([vim, '--version'], text=True)
assert vim_version.startswith('VIM - Vi IMproved 8.2 ')
assert re.search(r'^\+arabic\s', vim_version, re.MULTILINE), 'Native reference requires +arabic (build with --with-features=big)'
cases = []
for text in ['a\u0301a\u0301', 'a\u0301b', 'a\u0301', 'a\u0301a\u0301b', 'aa']:
    for pattern in [r'\(a\|.\)\1', r'\(a\|.\)\@=.', r'a\|.\@=.', r'\(a\|.\)b', r'\(.\|a\)\1', r'\(a\|.\)\@!.']:
        cases.append({'text': text, 'pattern': pattern})


for text in ['a\u0301a\u0301', 'a\u0301aa', 'aa\u0301', 'a\u0301ab', 'a\u0301b', '\u0301\u0301', 'A\u0301a\u0301', 'Σ\u0301ς\u0301', 'لاالا', 'a\u0301aaaab', 'a\u0301', 'a\u0301bb']:
    for pattern in [
        r'\(.\)\1', r'\(a\)\1', r'\(.\)\@=\1', r'\(a.\)\@=\1',
        r'\(a\|.\)\@=\1', r'\(a*\)\1', r'\(a*\)\1.', r'\(b\)\?\1.',
        r'\(a\)\?\1.', r'\(a\|.\)\1.', r'\(.\|a\)\1.',
        r'a\|\(.\)\1', r'\(.\)\1\|a', r'\(a.\|.\)\1',
        r'a\|.\@!.', r'.\@=a\|.', r'a\|a\@=.', r'\(a\|.\)\@!.',
        r'\(a\+\)\@<=b', r'\(a*\)\@<=b', r'\(a\{-}\)\@<=b', r'\(a\|aa\)\@<=b',
        r'\(.\)\@<=b', r'\(a\)\@<!b', r'\(.\@=.\)\@=.',
        r'\(.\@!.\)\@=.', r'\(\(.\)\@=.\)\1',
        r'\(a\)\1\@=.', r'\(.\)\1\@=.', r'\(.\)\1\@!.',
        r'\(.\)\@=\1\zs.', r'\(.\zs\)\@=.', r'\(.\ze\)\@=.',
        r'\(a\|.\)\1*', r'\(a*\)*\1', r'\(.\)*\1', r'\(.\)\?\1',
        r'\(Σ.\)\1', r'\(لا\)\1', r'\(.\)\1\>', r'\<\(.\)\1',
    ]:
        for ignore, smart in [(False, False), (True, False), (True, True)]:
            cases.append({'text': text, 'pattern': pattern, 'ignore_case': ignore, 'smart_case': smart})


# Keep every original counterexample and exercise its other magic spellings.
for original in cases[:30]:
    for mode in [r'\m', r'\M', r'\V', r'\v']:
        body = original['pattern']
        if mode in [r'\M', r'\V']:
            body = body.replace('.', r'\.')
        elif mode == r'\v':
            for token in ['(', ')', '|', '@']:
                body = body.replace('\\' + token, token)
        cases.append({**original, 'pattern': mode + body})
for keyword in ['@,48-57,_,192-255', '@,45', '35']:
    for text in ['a\u0301a\u0301', '#\u0301#\u0301']:
        for pattern in [r'\<\(.\)\1', r'\(.\)\1\>', r'\(.\)\@=\<.', r'\<\(.\)\@=.']:
            cases.append({'text': text, 'pattern': pattern, 'keyword': keyword})
for text in ['a\u0301a\u0301', 'a\u0301b', '\u0301\u0301', 'a\u0301']:
    for pattern in ['\\(.\\)\\@=a\u0301', '\\(.\\)\\@=\u0301', 'a\\|.\\@=a\u0301',
                    '\\(.\\)\\@=a\u0301\\1', '\\(.\\)\\@!a\u0301', '\\(a\u0301\\)\\@=.']:
        cases.append({'text': text, 'pattern': pattern})
for text in ['a\u0301b', 'a\u0301a\u0301']:
    for visual in [[0, 0], [0, 1], [1, 3], [3, 3]]:
        for pattern in [r'\%V.\@=.', r'.\@=.\%V', r'\%V\(.\)\1']:
            cases.append({'text': text, 'pattern': pattern, 'visual': visual})

for text in ['a\u0301a\u0301', 'a\u0301b', '\u0301\u0301', 'a\u0301']:
    for pattern in ['\\(\\(.\\)\\@=a\u0301\\)\\1', '\\(\\(.\\)\\@=a\u0301\\)\\1\\zs.']:
        cases.append({'text': text, 'pattern': pattern})

for text in ['aa', 'aaaab', 'abab', 'a', '', 'b', 'aabb']:
    for pattern in [r'\(\(.\)\@=.\)\1', r'\(a\|aa\)\@<=b', r'\(b\)\?\1.', r'\(.\)\@=\1\zs.', r'\(.\zs\)\@=.', r'\(.\ze\)\@=.', r'\(.\)\1', r'\(a*\)*\1', r'\%(..\zs\)\@=.', r'\%(..\ze\)\@=.', r'\%(ab\ze\)\@=.']:
        cases.append({'text': text, 'pattern': pattern})

for pattern in [r'\%(..\zs\)\@=.', r'\%(..\ze\)\@=.', '\\%(a\u0301b\\ze\\)\\@=.']:
    cases.append({'text': 'a\u0301bc', 'pattern': pattern})

for text in ['aa', 'ab', 'bb', 'a\u0301a\u0301', 'b\u0301b\u0301']:
    for pattern in [r'\(\%(\(b\)\|.\)\@=.\)\1', r'\(\%(\(a\)\|.\)\@=.\)\1', r'\(\%(\(b\)\|.\)\@=.\)\1.']:
        cases.append({'text': text, 'pattern': pattern})

for text in ['a\u0301bc', 'a' + '\u0301' * 40 + 'b', 'abab']:
    for pattern in [r'\(.\{2}\)\@=\1', r'\(.\{2}\)\@<=c', r'\(.\)\@<=b', r'\(a\)\{0}\1']:
        cases.append({'text': text, 'pattern': pattern})

# Preserve Native bounded-width scheduling, invisible ends and split limits.
inners = [
    'a',
    'a*',
    'a\\?',
    'a\\{0,4}',
    'a\\{0,5}',
    'a\\{2}',
    '\\%(a\\|aa\\)',
    '\\%(a\\|a\\|a\\|a\\|a\\)',
    '\\%(a\\|a\\|a\\|a\\|a\\|a\\)',
    '\\%(a\\?a\\?a\\?a\\?\\)',
    '\\%(a\\?a\\?a\\?a\\?a\\?\\)',
    '.',
    'á',
    '\\d',
    '[a]',
    '\\%(a\\@=a\\)',
]
for text in ['aaaaaaaa', 'ááá', '12aa']:
    for inner in inners:
        for pattern in [r'\(\(' + inner + r'\)\@<=.\)\1', r'\(' + inner + r'\ze\)\@<=.']:
            cases.append({'text': text, 'pattern': pattern})

# Bound the backward scan using Native source widths and rewind whole clusters.
for count in [10, 20, 40]:
    for pattern in [r'\(.\{2}\)\@<=c', r'\(.\)\@<=c']:
        cases.append({'text': 'a' + '\u0301' * count + 'b' + '\u0301' * count + 'c', 'pattern': pattern})
for count in [0, 1, 5, 10, 20, 21, 22, 40]:
    for a, b in [('a', 'b'), ('1', '2'), ('漢', '字'), ('ل', 'ا')]:
        marks = '\u0301' * count
        text = a + marks + b + marks + 'c'
        inners = [r'.\{2}', r'\a\{2}', r'\d\{2}', r'[a-b]\{2}', r'[a-z]\{2}',
                  r'[[:alpha:]]\{2}', r'.\{0,2}', r'.*', a + marks + b + marks,
                  r'\%(' + a + marks + r'\|' + b + marks + r'\)\{2}']
        for inner in inners:
            for kind in ['<=', '<!']:
                cases.append({'text': text, 'pattern': r'\(' + inner + r'\)\@' + kind + 'c'})

# Quoted composing branches and collection tails retain their source widths.
for mark in ['\u0301', '\u20d0']:
    for count in [1, 2, 10, 20, 30, 40]:
        inner = r'\%(' + chr(92) + mark * count + r'\|á\).'
        cases.append({'text': 'a' + '\u0301' * 40 + 'b' + '\u0301' * 40 + 'c',
                      'pattern': r'\(' + inner + r'\)\@<=c'})
for inner in ['[a-ź]', '[a-źa-z]']:
    cases.append({'text': 'a' + '\u0301' * 5 + 'b' + '\u0301' * 5 + 'c',
                  'pattern': r'\(' + inner + r'\{2}\)\@<=c'})

# Native POSIX classes retain Unicode membership in each mode and engine path.
characters = ['é', 'É', '日', 'µ', 'ª', 'º', 'Σ', 'σ', 'ς', 'K', 'Å', 'ǅ',
              'İ', 'ı', 'ß', 'ẞ', '😀', '\u00a0', '\u200b', '\u2060', 'ᵃ', 'ⅰ', 'Ⅰ', '\u0085']
for prefix, opening, left, right, assertion, dot in [
    ('', '[', r'\(', r'\)', r'\@', '.'),
    (r'\m', '[', r'\(', r'\)', r'\@', '.'),
    (r'\M', r'\[', r'\(', r'\)', r'\@', r'\.'),
    (r'\V', r'\[', r'\(', r'\)', r'\@', r'\.'),
    (r'\v', '[', '(', ')', '@', '.'),
]:
    for name in ['alnum', 'alpha', 'blank', 'cntrl', 'digit', 'graph',
                 'lower', 'print', 'punct', 'space', 'upper', 'xdigit']:
        for text in characters:
            for negation in ['', '^']:
                cases.append({'text': text, 'pattern': prefix + opening + negation + '[:' + name + ':]]'})
    for name in ['lower', 'upper', 'print']:
        for text in ['é', 'É', 'ǅ', 'ß', '日', '😀', '\u200b', 'a']:
            atom = opening + '[:' + name + ':]]'
            for ending in ['x', 'X']:
                for ignore, smart in [(False, False), (True, False), (True, True)]:
                    for suffix in ['', r'\c', r'\C']:
                        cases.append({'text': text + ending, 'pattern': prefix + atom + 'X' + suffix,
                                      'ignore_case': ignore, 'smart_case': smart})
            for negation in ['', '^']:
                atom = opening + negation + '[:' + name + ':]]'
                for body in [left + atom + right + r'\1',
                             left + atom + right + assertion + '=' + atom,
                             left + atom + right + assertion + '<=' + dot]:
                    cases.append({'text': text * 2, 'pattern': prefix + body})

# Fixed Native folding must not gain newer Unicode equivalents.
for text in ['K', 'ſ', 'I', 'i', 'İ', 'ı', '\u1c89', '\u1c8a']:
    for pattern in [r'[a-z]\c', r'\l\c', r'i\c', '\u1c89' + r'\c']:
        cases.append({'text': text, 'pattern': pattern})
for a, b in [('k', 'K'), ('K', 'k'), ('s', 'ſ'), ('ſ', 's'), ('ß', 'ẞ'), ('ẞ', 'ß'), ('\u1c89', '\u1c8a')]:
    cases.append({'text': a + b, 'pattern': r'\(.\)\1\c'})
for pattern, text in [('ǅ', 'ǆ'), ('[ǅ]', 'ǆ'), ('\u1c89a', '\u1c89A')]:
    cases.append({'text': text, 'pattern': pattern, 'ignore_case': True, 'smart_case': True})

# Query actual Native behavior for every proposed equivalence-class member pair.
source = Path('crates/rv-regex/src/casefold_data.rs').read_text().split('const CLASSES:', 1)[1]
classes = re.findall(r'\(0x[0-9a-f]+, "((?:\\u\{[0-9a-f]+\})+)"\)', source)
assert len(classes) == 1384
for encoded in classes:
    members = [chr(int(code, 16)) for code in re.findall(r'\\u\{([0-9a-f]+)\}', encoded)]
    for a in members:
        for b in members:
            cases.append({'text': b, 'pattern': '[' + a + ']' + r'\c'})
            cases.append({'text': b, 'pattern': a + r'\c'})
            cases.append({'text': a + b, 'pattern': r'\(.\)\1\c'})

for prefix, opening in [('', '['), (r'\m', '['), (r'\M', r'\['), (r'\V', r'\['), (r'\v', '[')]:
    for members in ['a-z', 'A-Z', 'A-Za-z', 'A-Za-z_', '0-9A-Za-z_', '0-9', '0-7', '0-9A-Fa-f', 'k-z', 'A-ZA']:
        for negation in ['', '^']:
            for text in ['a', 'A', 'k', 'K', 's', 'S', 'K', 'ſ', 'é', '\u1c89', '\u1c8a']:
                for suffix in ['', r'\c', r'\C']:
                    cases.append({'text': text, 'pattern': prefix + opening + negation + members + ']' + suffix,
                                  'ignore_case': True, 'smart_case': True})

# Preserve the whole corpus above and probe literal byte widths across tails,
# composing boundaries, physical lines, magic modes and effective case flags.
for expected, actual in [('ß', 'ẞ'), ('Å', 'Å'), ('ſ', 'S'),
                         ('K', 'k'), ('Ⱥ', 'ⱥ'), ('Ã', 'Ã')]:
    for text in [actual, actual + 'xy', actual + 'XY', actual + 'x' + actual,
                 actual + '\u0301x', '!' + actual, actual + '\n' + actual]:
        for tail in ['', 'x', 'xy']:
            for prefix in ['', r'\m', r'\M', r'\V', r'\v']:
                for suffix, ignore in [(r'\c', False), (r'\C', True), ('', True)]:
                    cases.append({'text': text, 'pattern': prefix + expected + tail + suffix,
                                  'ignore_case': ignore})

# Native initial lookup and live-state admission are distinct.
for first, equivalent in [('k', 'K'), ('s', 'ſ')]:
    for text in [equivalent, equivalent + 'x', first + equivalent, first + ' ' + equivalent, equivalent + first, first + 'x' + equivalent + 'x']:
        for pattern in [r'\(' + first + r'\)\c', first + r'.\c', first + r'\+\c',
                        r'\(' + first + r'\|' + first + r'x\)\c', first + r'\?x\c']:
            cases.append({'text': text, 'pattern': pattern})
for text, pattern in [
    ('kKY', '\\(kX\\|kY\\)\\c'),
    ('kK', 'k\\+\\c'),
    ('Kx', 'k\\?x\\c'),
    ('k!\nKX', '\\%(k\\_.*Z\\|kX\\)\\c'),
    ('k!\nkX', '\\%(k\\_.*Z\\|kX\\)\\c'),
    ('K', '\\%()k\\c'),
    ('K', '\\%(^\\)k\\c'),
    ('K', 'k*k\\c'),
    ('K', '^\\{2}k\\c'),
    ('kKK', '\\(k\\)\\1\\c'),
    ('kKX', 'kX\\@=\\c'),
    ('sſſ', '\\(s\\)\\1\\c'),
    ('sſX', 'sX\\@=\\c'),
]:
    cases.append({'text': text, 'pattern': pattern})


# Cross grammar shape, current-line liveness and magic spellings without
# replacing the original counterexamples or relaxing capture-byte comparison.
for first, equivalent in [('k', 'K'), ('s', 'ſ')]:
    texts = [equivalent, equivalent + 'X', equivalent + 'Y', first + equivalent + 'Y',
             first + 'X' + equivalent + 'Y', first + ' ' + equivalent + 'Y',
             equivalent + first + 'Y', first + equivalent * 2 + 'XX',
             first + '\n' + equivalent + 'X', first + '\n' + first + 'X',
             first + '\u0301' + equivalent + 'Y', equivalent + '\u0301X']
    for prefix, left, noncap, right, alternate, dot, star, plus, optional, brace, look, anchor, word in [
        ('', r'\(', r'\%(', r'\)', r'\|', '.', '*', r'\+', r'\?', r'\{', r'\@', '^', r'\<'),
        (r'\m', r'\(', r'\%(', r'\)', r'\|', '.', '*', r'\+', r'\?', r'\{', r'\@', '^', r'\<'),
        (r'\M', r'\(', r'\%(', r'\)', r'\|', r'\.', r'\*', r'\+', r'\?', r'\{', r'\@', '^', r'\<'),
        (r'\V', r'\(', r'\%(', r'\)', r'\|', r'\.', r'\*', r'\+', r'\?', r'\{', r'\@', r'\^', r'\<'),
        (r'\v', '(', '%(', ')', '|', '.', '*', '+', '?', '{', '@', '^', '<'),
    ]:
        patterns = [left + first + right, first + dot, first + plus,
                    first + star + first, first + optional + first,
                    first + brace + '0,4}' + first, first + brace + '0,5}' + first,
                    first + brace + '1,2}',
                    left + first + 'X' + alternate + first + 'Y' + right,
                    first + 'X' + look + '=', first + dot + look + '=X',
                    first + look + '=' + dot, left + first + right + r'\1',
                    noncap + anchor + right + first, noncap + right + first,
                    word + first, anchor + first,
                    noncap + first + r'\_.' + star + 'Z' + alternate + first + 'X' + right]
        for text in texts:
            for body in patterns:
                cases.append({'text': text, 'pattern': prefix + body + r'\c'})
    for text in [equivalent, first + equivalent + 'Y']:
        for body in [r'\(' + first + r'\)', first + r'\+', r'\(' + first + r'X\|' + first + r'Y\)']:
            for ignore, smart, suffix in [(True, False, ''), (True, True, ''), (True, False, r'\C')]:
                cases.append({'text': text, 'pattern': body + suffix,
                              'ignore_case': ignore, 'smart_case': smart})


# Native queues boundary/Visual tests before evaluating them as well.
cases.extend([{'text': 'kK', 'pattern': 'k$\\c'}, {'text': 'sſ ', 'pattern': 's\\>\\c'}, {'text': 'kK ', 'pattern': 'k\\>\\c'}, {'text': 'kK', 'pattern': 'k\\%V\\c', 'visual': [4, 4]}])

for first, equivalent in [('k', 'K'), ('s', 'ſ')]:
    for prefix, end, word_end in [('', '$', r'\>'), (r'\m', '$', r'\>'),
                                   (r'\M', '$', r'\>'), (r'\V', r'\$', r'\>'),
                                   (r'\v', '$', '>')]:
        for text in [equivalent + ' ', first + equivalent + ' ', first + equivalent,
                     first + ' ' + equivalent, first + equivalent * 2 + 'X',
                     first + '\n' + equivalent + ' ']:
            for body in [first + end, first + word_end]:
                for keyword in ['@,48-57,_,192-255', '@,35', '35']:
                    cases.append({'text': text, 'pattern': prefix + body + r'\c', 'keyword': keyword})


# Explicit witnesses for the design correspondence table and routing syntax.
def requirement(name, fixtures, **options):
    for text, pattern in fixtures:
        cases.append({'text': text, 'pattern': pattern, 'requirement': name, **options})

for tag, prefix, dot, plus, group, star, alt, opening in [
    ('magic_v', r'\v', '.', '+', '(ab)', '*', '|', '['),
    ('magic_m', r'\m', '.', r'\+', r'\(ab\)', '*', r'\|', '['),
    ('magic_M', r'\M', r'\.', r'\+', r'\(ab\)', r'\*', r'\|', r'\['),
    ('magic_V', r'\V', r'\.', r'\+', r'\(ab\)', r'\*', r'\|', r'\['),
]:
    requirement(tag, [(text, prefix + pattern) for text, pattern in [
        ('xabcz', 'ab'), ('aXb', 'a' + dot + 'b'), ('xaaab', 'a' + plus + 'b'),
        ('xabab', group + star), ('xcat', 'dog' + alt + 'cat'), ('x5', opening + '0-9]')]])
requirement('non_greedy', [
    ('a12b34b', r'a.\{-}b'), ('aaab', r'a\{-1,3}b'), ('x12345', r'\d\{-}'),
    ('12345', r'\d\{-2,4}'), ('baaac', r'a\{-}'), ('baaac', r'a\{-2,}'),
    ('baaaac', r'a\{-,2}'), ('baaaac', r'a\{-2}'), ('日本本語', r'日.\{-}語'),
    ('ababx', r'\(ab\)\{-}x'), ('aaab', r'\va{-1,3}b'), ('a12b34b', r'\Va\.\{-}b')])
for ignore, smart in [(False, False), (True, False), (True, True)]:
    requirement('case_flags', [('FOO Foo foo', p) for p in ['foo', 'Foo', r'FOO\c', r'foo\C']],
                ignore_case=ignore, smart_case=smart)
requirement('match_bounds', [
    ('abcdef', r'ab\zscd'), ('abcdef', r'ab\zecd'), ('abcdef', r'ab\zscd\zeef'),
    ('abcdef', r'\zsabc\ze'), ('abcdef', r'a\zsbc\zsd'), ('abcdef', r'ab\zec\zede'),
    ('abcdef', r'abc\zedef\zs'), ('foobar', r'\(foo\)\zsbar'),
    ('日本語', r'日\zs本\ze語'), ('abc', r'\zsabc'), ('abc', r'abc\ze'), ('abc', r'a\zs\zeb')])
requirement('word_boundaries', [
    ('foo bar', r'\<foo\>'), ('xfoo foo', r'\<foo'), ('foobar foo', r'foo\>'),
    ('日本 文', r'\<日本\>'), ('_foo foo_', r'\<foo\>'), ('foo_ foo', r'foo\>'),
    ('a foo b', r'\<foo'), ('foo!', r'foo\>'), ('!foo', r'\<foo'),
    ('foo-bar', r'\<bar\>'), ('文 日本', r'日本\>'), ('_foo_', r'\<_foo_\>')])
requirement('visual', [('abcde', p) for p in
    [r'\%Vbcd', r'bcd\%V', r'\%Vbcd\%V', r'bc\%V', r'cd\%V', r'\%Vbc', r'\%Vb\|bc']], visual=[1, 3])
requirement('visual', [('日本語', p) for p in
    [r'\%V日本語', r'日本\%V', r'日\%V', r'\%V本', r'語\%V']], visual=[0, 3])
requirement('backreference', [
    ('xabab', r'\(ab\)\1'), ('aabaa', r'\(a\+\)b\1'), ('abccab', r'\(ab\)\(c\)\2\1'),
    ('日本日本', r'\(日本\)\1'), ('foo foo', r'\(foo\) \1'), ('aa', r'\(.\)\1'),
    ('abab', r'\v(ab)\1'), ('xyyx', r'\(x\)\(y\)\2\1'), ('abcabc', r'\(...\)\1'),
    ('xx', r'\(x\)\1'), ('ab', r'\(.\)\1'), ('本本', r'\(本\)\1')])
requirement('lookahead', [('foobar', r'foo\(bar\)\@='), ('abc', r'a\@=a'),
    ('xbc', r'a\@=a'), ('aab', r'\(a\+\)\@=a'), ('abc', r'a\(bc\)\@='), ('日本', r'日\@=日')])
requirement('negative_lookahead', [('foox', r'foo\(bar\)\@!'), ('abc', r'x\@!a'),
    ('abc', r'a\@!a'), ('xbc', r'a\@!x'), ('日本', r'文\@!日'), ('aab', r'b\@!a')])
requirement('lookbehind', [('aaab', r'\(a\+\)\@<=b'), ('abc', r'\(ab\)\@<=c'),
    ('ab', r'a\@<=b'), ('xb', r'a\@<=b'), ('日本', r'日\@<=本'), ('aaab', r'\(a*\)\@<=b')])
requirement('negative_lookbehind', [('xb', r'a\@<!b'), ('ab', r'a\@<!b'),
    ('日本', r'文\@<!本'), ('ab', r'x\@<!a'), ('日本', r'日\@<!本'), ('abc', r'z\@<!c')])

# Preserve the rejected repetition/assertion combination as an error witness.
cases.append({'text': 'aab', 'pattern': r'a\+\@=a'})

# Count explicit requirement fixtures, rather than guessing syntax from strings.
required = ['magic_v', 'magic_m', 'magic_M', 'magic_V', 'non_greedy', 'case_flags',
            'match_bounds', 'word_boundaries', 'visual', 'backreference', 'lookahead',
            'negative_lookahead', 'lookbehind', 'negative_lookbehind']
requirement_counts = {name: sum(c.get('requirement') == name for c in cases) for name in required}
assert all(count >= 5 for count in requirement_counts.values()), requirement_counts
assert sum(requirement_counts.values()) >= 100, requirement_counts

with tempfile.TemporaryDirectory(prefix='rust-vim-regex-nonlinear-') as directory:
    root = Path(directory)
    # Vim strings cannot represent an embedded NUL. Its buffer and command-line
    # input use NL for file NUL; encode that before crossing the JSON boundary.
    native_inputs = [{'pattern': c['pattern'].replace('\0', '\n'),
                      'lines': [line.replace('\0', '\n') for line in c['text'].split('\n')], 'ignore_case': c.get('ignore_case', False), 'smart_case': c.get('smart_case', False), 'keyword': c.get('keyword','@,48-57,_,192-255'), **({'visual': c['visual']} if 'visual' in c else {})} for c in cases]
    (root / 'cases.json').write_text(json.dumps(native_inputs, ensure_ascii=False))
    (root / 'probe.vim').write_text(r'''
set encoding=utf-8
let cases=json_decode(join(readfile('cases.json'),"\n"))
let results=[]
function! CaptureBytes(lines)
  let bytes=[]
  let first=1
  for line in a:lines
    if !first
      call add(bytes,10)
    endif
    let first=0
    for i in range(strlen(line))
      let byte=char2nr(strpart(line,i,1))
      call add(bytes,byte==10 ? 0 : byte)
    endfor
  endfor
  return bytes
endfunction
function! Observe()
  if empty(g:groups)
    let g:groups=map(range(0,9),'submatch(v:val,1)')
  endif
  return submatch(0)
endfunction
for c in cases
  silent %delete _
  call setline(1,c.lines)
  call cursor(1,1)
  let &ignorecase=c.ignore_case
  let &smartcase=c.smart_case
  let &l:iskeyword=c.keyword
  if has_key(c,'visual')
    call cursor(1,c.visual[0]+1)
    normal! v
    call cursor(1,c.visual[1]+1)
    execute "normal! \<Esc>"
    " cursor() rounds composing marks to their base; this API accepts scalar
    " byte positions, so store exactly those positions in the selection marks.
    call setpos("'<", [0,1,c.visual[0]+1,0])
    call setpos("'>", [0,1,c.visual[1]+1,0])
    if getpos("'<")[1:2] != [1,c.visual[0]+1] || getpos("'>")[1:2] != [1,c.visual[1]+1]
      cquit 3
    endif
  endif
  call cursor(1,1)
  let @/=c.pattern
  let v:errmsg=''
  let groups=[]
  silent! let start=searchpos(c.pattern,'cnW')
  if !empty(v:errmsg)
    call add(results,{'error':v:true})
  elseif start[0]==0
    call add(results,{'error':v:false,'start':v:null,'lines':[]})
  else
    let byte=line2byte(start[0])+start[1]-2
    let string_match=matchstrpos(getline(start[0]),c.pattern)
    " Reuse @/ so a raw LF in the pattern cannot split this Ex command.
    silent! %s##\=Observe()#ge
    if !empty(v:errmsg) || empty(groups)
      call add(results,{'error':v:true})
    else
      let bytes=map(copy(groups),'CaptureBytes(v:val)')
      let end=byte+len(bytes[0])
      if len(groups[0])==1 && string_match[1]==start[1]-1 && string_match[0]==groups[0][0]
        let end=byte+string_match[2]-string_match[1]
      endif
      call add(results,{'error':v:false,'start':byte,'end':end,'lines':groups,'capture_bytes':bytes})
    endif
  endif
endfor
call writefile([json_encode(results)],'native.json')
qa!
''')
    subprocess.run([vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe.vim'], cwd=root, check=True, timeout=60)
    raw = json.loads((root / 'native.json').read_text())
    native = []
    for value in raw:
        if value['error']:
            native.append({'error': True})
        elif value['start'] is None:
            native.append({'error': False, 'match': None, 'groups': []})
        else:
            # Each submatch(,1) element is one buffer line: embedded NL is file
            # NUL, while the boundaries between elements are actual line breaks.
            groups = ['\n'.join(line.replace('\n', '\0') for line in group) for group in value['lines']]
            start = value['start']
            native.append({'error': False, 'match': [groups[0], start, value['end']], 'groups': groups, 'capture_bytes': value['capture_bytes']})
    rust_cases = [{**c, 'text': c['text'] + '\n', 'capture_bytes': True} for c in cases]
    rust = []
    for begin in range(0, len(rust_cases), 150):
        if begin % 1500 == 0:
            print(f'regex nonlinear observed {begin}/{len(rust_cases)}', flush=True)
        rust.extend(json.loads(subprocess.check_output(['target/debug/examples/regex-driver'], input=json.dumps(rust_cases[begin:begin + 150]).encode(), timeout=60)))
    Path('target/regex-nonlinear-differential.json').write_text(json.dumps({'requirements': requirement_counts, 'vim_version': vim_version, 'vim_executable': vim, 'cases': cases, 'native_inputs': native_inputs, 'rust_inputs': rust_cases, 'vim_raw': raw, 'vim': native, 'rust': rust}, ensure_ascii=False, indent=2))
    assert len(cases) == len(native) == len(rust)
    for case, expected, actual in zip(cases, native, rust):
        if case.get('requirement'):
            assert not expected['error'] and not actual['error'], (case, expected, actual)
    failures = [(index, case, expected, actual) for index, (case, expected, actual) in enumerate(zip(cases, native, rust)) if expected != actual]
    print('failures', len(failures))
    for failure in failures[:30]: print(failure)
    assert not failures
print(f'regex nonlinear: {len(cases)} Native buffer ranges/all captures/errors matched; requirements {requirement_counts}')
