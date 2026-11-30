#!/usr/bin/env python3
"""Compare the everyday command vocabulary (docs/everyday-vocabulary-plan.md)
against the reference Vim: text, cursor, registers and marks after each key
sequence. Usage: differential-everyday.py [group ...] [-j N]"""
import argparse
import os
import sys
from concurrent.futures import ProcessPoolExecutor

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ.setdefault('RV_DIFF_DRIVER', 'target/debug/examples/everyday-driver')
from differential import compare  # noqa: E402

CODE = 'fn main() {\n    let x = (a + b) * [c, d];\n    if x { y(1, "(") }\n}'
PROSE = 'one two. three\n\nfour five\n  six\n\n\nseven 日本語 eight'
JAPANESE = '日本語のテキスト、カタカナ。\n漢字abcひらがな'


def find_cases():
    cases = []
    texts = ['abc abc abc', 'a,b,c;d', '日本語、日本語。', 'x(y(z))', '', 'éxé', 'aaa\nbab']
    for text in texts:
        for keys in ['fa', 'fb', '2fb', 'f,', 'f日', 'f語', 'ta', 'tb', '2tb', 'tc;', 'fb;', 'fb;;', 'fb,',
                     '$Fa', '$Fb', '$2Fb', '$Ta', '$Tb', '$Tb;', '$Tb,', 'fz', '9fb', 'fe', 'Fe', 'fx;',
                     'ta;', 'tb2;', '$Fa;,', 'f(;', 'f)', 'jfb']:
            cases.append((text, keys))
    for text in ['abc abc abc', 'a(b) c(d)', '日本語、日本語。']:
        for op in ['d', 'c', 'y']:
            for motion in ['fb', 'tb', '2fc', '$Fa', '$Ta', 'f)', 't)', 'fz', 'f、', 't。', 'fb;', 'Fa']:
                tail = 'X\x1b' if op == 'c' else ''
                cases.append((text, op + motion + tail))
                cases.append((text, 'l' + op + motion + tail))
    for text in ['abc abc abc', 'a.b.c.d.e']:
        for keys in ['dfb.', 'dtb.', 'd2fb.', 'fbd;.', 'cfbX\x1b.', 'dfbu', 'vfbd', 'vtbd', 'v2fby', 'v$Fad',
                     'vf.;d', 'dfbFa;', 'dt.;.']:
            cases.append((text, keys))
    return cases


def word_cases():
    cases = []
    texts = ['one two.three  four', 'a.b c-d\n\ne,f  g', '日本語 カタカナ abc', '  x\n\n  y', 'foo bar\nbaz',
             'one-two three', '']
    for text in texts:
        for keys in ['E', 'EE', '3E', 'GE', '$ge', '$gE', 'Gge', 'GgE', 'G$2ge', 'G$3gE', 'wge', 'wwgE',
                     'jge', 'jgE', 'G$9ge', 'ge']:
            cases.append((text, keys))
        for op in ['d', 'c', 'y']:
            tail = 'X\x1b' if op == 'c' else ''
            for motion in ['E', '2E', 'ge', 'gE', '2ge']:
                cases.append((text, '$' + op + motion + tail))
                cases.append((text, 'w' + op + motion + tail))
        cases.append((text, 'vEd'))
        cases.append((text, '$vged'))
        cases.append((text, 'wdE.'))
    return cases


def percent_cases():
    cases = []
    texts = [CODE, '(a [b] {c})', 'x = "(" + (y)', "c = '(' + (z)", 'a\\(b)c)', '/* a ( */ b',
             '#if A\nx\n#else\ny\n#endif', '((\n))', 'no brackets', '日本(語)テ', 'a) (b', '(a "x)" b)',
             '[1, [2, 3]]', '{\n  {\n  }\n}', 'foo /* bar */ baz', '  #ifdef X\n #if Y\n#endif\n #endif']
    for text in texts:
        for keys in ['%', '%%', 'l%', '$%', 'j%', 'G%', 'jl%', 'w%', '3l%', 'f*%', 'f/%', '$h%']:
            cases.append((text, keys))
        for op in ['d', 'c', 'y']:
            tail = 'X\x1b' if op == 'c' else ''
            for prefix in ['', '$', 'j']:
                cases.append((text, prefix + op + '%' + tail))
        cases.append((text, 'v%d'))
        cases.append((text, 'd%u'))
    lines = '\n'.join('line %d' % i for i in range(1, 41))
    for keys in ['50%', '1%', '100%', '101%', '33%', 'G25%', '50%``', 'd50%', 'y25%', '2d25%', '75%dd']:
        cases.append((lines, keys))
    return cases


def paragraph_cases():
    cases = []
    texts = [PROSE, 'a\nb\n\nc\nd', '\n\na\n\n', 'only one line', '.PP\na\n.SH x\nb\n.XX\nc',
             'a\n\x0cb\nc', 'a\n \nb', 'x\n\n\ny\n\nz']
    for text in texts:
        for keys in ['}', '}}', '2}', 'G{', 'G{{', 'G2{', '9}', 'G9{', 'j}', 'G$k{', '}``', '$}', '}{']:
            cases.append((text, keys))
        for op in ['d', 'c', 'y']:
            tail = 'X\x1b' if op == 'c' else ''
            for motion in ['}', '{', '2}']:
                for prefix in ['', 'j', 'G', 'jl']:
                    cases.append((text, prefix + op + motion + tail))
        cases.append((text, 'v}d'))
        cases.append((text, 'V}d'))
        cases.append((text, 'd}.'))
    return cases


def screen_cases():
    long = '\n'.join(('l%d' % i) + ('  x' * (i % 3)) for i in range(1, 61))
    wrapped = '\n'.join(('w%d ' % i) + ('abcdefghij' * (12 if i % 5 == 0 else 1)) for i in range(1, 41))
    short = 'a\n  b\nc\n\td\ne'
    cases = []
    for text in [long, wrapped, short]:
        for keys in ['H', 'M', 'L', '3H', '3L', '99H', '99L', 'GH', 'GM', 'GL', 'Gk3L', '50GH', '\x04M',
                     'L``', 'dL', 'dH', 'yL', 'GdH', 'GyM', 'dM', 'cMX\x1b', 'VLd', 'G2dH', 'd3L.']:
            cases.append((text, keys))
    return cases


def ident_cases():
    cases = []
    texts = ['foo bar foo', 'foo.bar foo.baz bar', 'a_b x a_b', '  ...  foo foo', 'x[1] x[2] x',
             '日本語 abc 日本語', 'Foo foo FOO', 'a.b a.b a.b', 'fooo foo', 'x$y x$y', '/a/ /a/', '']
    for text in texts:
        for keys in ['*', '#', '2*', 'g*', 'g#', '**', '*N', '*n', 'w*', '$#', '*``', 'W*', '$*']:
            cases.append((text, keys))
        for op in ['d', 'c', 'y']:
            tail = 'X\x1b' if op == 'c' else ''
            cases.append((text, op + '*' + tail))
            cases.append((text, '$' + op + '#' + tail))
        cases.append((text, 'v*d'))
        cases.append((text, 'd*.'))
    cases.append(('foo Foo foo', ':set ic scs\r*'))
    cases.append(('Foo foo Foo', ':set ic scs\r*n'))
    cases.append(('foo\nbar\nfoo', '*'))
    return cases


def object_cases():
    cases = []
    groups = [
        (['one two.three  four', 'a.b c-d\n\ne,f  g', '日本語 カタカナ abc', '  x\n\n  y', ''],
         ['', 'w', '$', 'j', 'll'], ['iW', 'aW', '2iW', '2aW']),
        (["pre 'a\\'b' post", "'one' xx 'two'", "it's 'q'", "pre ''  tail", "x `cmd` y", "`a` `b`", "'日本' z"],
         ['', 'l', '5l', '$'], ["i'", "a'", "2i'", 'i`', 'a`']),
        (['x [a[b]c] y', '[\n  a\n  ]', '[]', 'x {a} {b}', 'f(x) { y { z } }', '{\n\tbody\n}', '<a <b> c>',
          'v = [1, "]", 2]', 'if x {\n    y;\n}\n', 'x <日本> y'],
         ['', 'l', '5l', '$', 'j', 'jl'], ['i[', 'a[', 'i]', 'i{', 'a{', 'iB', 'aB', 'i}', 'i<', 'a<', 'i>', '2i{', '2a[']),
        ([PROSE, 'a\nb\n\nc\nd', '\n\na\n\n', 'only one line', '.PP\na\n.SH x\nb', 'a\n  \nb\n\t\nc'],
         ['', 'j', 'jj', 'G', '3j'], ['ip', 'ap', '2ip', '2ap', '3ip']),
    ]
    for texts, prefixes, objects in groups:
        for initial in texts:
            for prefix in prefixes:
                for op in ['d', 'c', 'y']:
                    for obj in objects:
                        cases.append((initial, prefix + op + obj + ('X\x1b' if op == 'c' else '')))
                for obj in objects[:3]:
                    cases.append((initial, prefix + 'v' + obj + 'd'))
    for initial, keys in [('x [a[b]c] y', '4lvi[i[d'), ('x {a{b}c} y', '4lva{a{y'), ('x {a{b}c} y', '4ldi{.'),
                          (PROSE, 'vipipd'), (PROSE, 'vapapd'), (PROSE, 'jjVipd'), (PROSE, 'Gvipd'), (PROSE, 'dap.'),
                          ("a 'b' 'c'", "di'.") , ('one two', 'daW.'), ('x [a] [b]', 'di]fbdi[')]:
        cases.append((initial, keys))
    return cases


GROUPS = {
    'find': find_cases,
    'word': word_cases,
    'percent': percent_cases,
    'paragraph': paragraph_cases,
    'screen': screen_cases,
    'ident': ident_cases,
    'object': object_cases,
}


def run(case):
    group, (initial, keys) = case
    try:
        compare(initial, keys, observed_registers='/')
        return None
    except Exception as error:  # report every mismatch, do not stop
        return f'{group}: {initial!r} {keys!r}\n  {error}'


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('groups', nargs='*')
    parser.add_argument('-j', type=int, default=os.cpu_count())
    parser.add_argument('--max-report', type=int, default=20)
    args = parser.parse_args()
    groups = args.groups or list(GROUPS)
    cases = [(group, case) for group in groups for case in GROUPS[group]()]
    failures = []
    with ProcessPoolExecutor(args.j) as pool:
        for result in pool.map(run, cases, chunksize=4):
            if result:
                failures.append(result)
    for failure in failures[:args.max_report]:
        print(failure[:40000])
    print(f'{len(cases) - len(failures)}/{len(cases)} matched ({", ".join(groups)})')
    sys.exit(1 if failures else 0)


if __name__ == '__main__':
    main()
