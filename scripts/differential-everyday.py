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
    for keys in ['50%', '1%', '100%', '101%', '33%', 'G25%', '50%``', 'd50%', 'y25%', '2d25%', '75%dd', '10%', '99%', 'V20%d']:
        cases.append((lines, keys))
    return cases


def boundary_cases():
    expression = 'outer(日本, inner(a), ")", b)'
    braces = 'fn main() {\n  if ready { run(); }\n}'
    condition = ' #if A\none\n#if B\ntwo\n#endif\n#elif C\nthree\n#else\nfour\n#endif'
    return ([(expression, keys) for keys in
             ['w])', '$[(', 'fald])', 'fa2])', 'faw2[(', 'falv])d', 'fald])u', 'v[(d']] +
            [(braces, keys) for keys in
             ['jw[{', 'j$]}', 'j$2[{', 'j0d]}', 'j$y[{', 'j$99]}', 'G[{']] +
            [(condition, keys) for keys in
             ['j]#', 'j2]#', 'j99]#', 'G2[#', 'G99[#', 'jd]#', 'jd]#.', 'jv]#y', 'Gd[#u']])


def comment_cases():
    cases = []
    for text in ['a /*日*/ b /* a */ end', '/* unclosed', '/* a /* b */ c */',
                 'a /*/ b /**/ c', '// /* ignored\ntext', ' /* a\n // b */\nend', '"/*" x "*/"']:
        for keys in ['[/', '$[*', 'G$2[/', 'G$99[*', ']/', '2]*', '99]/', 'd]/', 'v]*d',
                     'G$d[/', 'G$y[*', 'd]/.', 'd]/u']:
            cases.append((text, keys))
    return cases


def section_cases():
    cases = []
    for text in ['single', 'top\n{\n  body\n}\nafter', 'a\n}\n  last', '{\n\n}', 'start\n\n.PP\n.SH header\nend',
                 '  one\n\fpage\nbody\n  end', '{\n{\n}\n}\nlast', 'first\n{']:
        for keys in [']]', '2]]', '9][', 'G[[', 'G[]', 'G2[[', 'j][', 'jy]]', 'jd]]',
                     'jd][', 'Gd[[', 'Gd[]', 'jv]]d', 'Gv[[d', 'd]]u', 'd]].']:
            cases.append((text, keys))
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


def scroll_cases():
    long = '\n'.join(('l%d' % i) + ('  x' * (i % 3)) for i in range(1, 101))
    wrapped = '\n'.join(('w%d ' % i) + ('abcdefghij' * (12 if i % 7 == 0 else 1)) for i in range(1, 61))
    short = 'a\n  b\nc'
    cases = []
    for text in [long, wrapped, short]:
        for keys in ['\x06', '\x06\x06', '2\x06', '\x06\x02', 'G\x02', 'G\x02\x02', 'G3\x02', '\x02', '9\x06',
                     '\x05', '5\x05', '30\x05', '\x05\x19', 'G\x19', 'G10\x19', '\x19', '50\x05\x19', '$\x05',
                     '\x06H', '\x06L', '\x06M', '\x05H', '3\x05L', 'G\x02H', 'G\x02L', 'G5\x19L',
                     '40Gzt', '40GztH', '40GztL', '40Gzz', '40GzzH', '40GzzL', '40Gzb', '40GzbH', '40GzbL',
                     '40Gz\rH', '40Gz.L', '40Gz-H', '30zt', '30ztH', '30zzL', '30zbH', '$40Gz\r', 'lz.', 'zb',
                     '\x06dd', '\x06\x06\x06\x06\x06\x06\x06', 'G\x06', '99\x06H', 'v\x06d', 'Vzz\x05d',
                     '30z-', '40Gz-L', '10z-H', 'Gz-', '50Gz-M']:
            cases.append((text, keys))
    return cases


def shift_cases():
    cases = []
    texts = ['a\nb\nc', '\tx\n  y\n\nz', '    four\n   three\n\t\tdeep', '', '日本\n  語', CODE]
    for text in texts:
        for keys in ['>>', '<<', '3>>', '2<<', '>j', '<j', '>G', 'G<gg', '>ip', '>}', '>2j', '>>.', '<<.', '>>u',
                     '3>>u', 'Vj>', 'Vj<', 'Vj3>', 'V2>', 'vj>', 'Vj>.', 'jma>>', 'l>>', '$>>', '>>j.', '5>>',
                     ':set sw=2\r>>', ':set sw=0 ts=4\r>>', ':set et\r>>', ':set et sw=3\r>j', ':set sr sw=4\r>>',
                     ':set sr sw=4\r<<', ':set sr sw=3\rVj>', ':set sr sw=4\rVG<']:
            cases.append((text, keys))
    return cases


def increment_cases():
    cases = []
    texts = ['x 5', 'x -5', 'abc', '0x0f', '0xFF', 'x 0x1f y', '007', '0b101', '9', '-1', 'a1b2', '99 apples',
             '0', 'x-0x10', '18446744073709551615', '-9223372036854775808', '日本 12 語', '08', '0o17', '1.5']
    for text in texts:
        for keys in ['\x01', '\x18', '5\x01', '5\x18', '$\x01', '$\x18', '\x01.', '\x013.', '\x01u', 'l\x01', '100\x18',
                     ':set nf=\r\x01', ':set nf=alpha\r\x01', ':set nf=alpha\r\x18', ':set nf=hex\r\x01', ':set nf=bin\r\x01',
                     ':set nf+=unsigned\r\x18', '\x01ma\x01`a']:
            cases.append((text, keys))
    return cases


def reselect_cases():
    cases = []
    texts = ['one two three\nfour five', 'abc\ndef\nghi', '日本語 テキスト']
    for text in texts:
        for keys in ['vlll\x1bgvd', 'vj\x1bgvd', 'Vj\x1bgvd', 'gvd', 'vl\x1bwvl\x1bgvd', 'vl\x1bwvlgvd', 'vl\x1bwvlgvgvd',
                     'vllo\x1bgvd', 'v$\x1bgv\x1bjgvd', 'vlyjgvd', 'vjoldd', 'vlloh\x1bx', 'Vjokd', 'vjOd',
                     'iX\x1bjgiY\x1b', 'AX\x1bjgiY\x1b', 'gix\x1b', 'iX\x1bjj2giY\x1b', 'iX\x1bggOn\x1bgiY\x1b',
                     'iX\x1bjgiY\x1bj.', 'ea!\x1bjjgi?\x1b']:
            cases.append((text, keys))
    return cases


def replace_cases():
    cases = []
    texts = ['abcdef', 'ab\ncd', '日本語テキスト', '', 'x\ty', 'e\u0301xe']
    for text in texts:
        for keys in ['RXY\x1b', 'lRXY\x1b', '$RXY\x1b', 'RXYZWVUTS\x1b', 'RXY\x7f\x1b', 'RXY\x7f\x7f\x7f\x1b',
                     'lRX\x7f\x7f\x1b', 'RX\rY\x1b', 'RX\rY\x7f\x7f\x7f\x1b', '2RXY\x1b', 'RXY\x1bj.',
                     'RXY\x1bu', 'R日本\x1b', 'R\tX\x1b', 'RXY\x1b0.', 'R\x1b']:
            cases.append((text, keys))
    return cases


def visual_cases():
    # Visual P is left out: Vim 9.1 keeps the register (patch 8.2.4242),
    # pinned 8.2.3995 treats it like p. A unit test checks the 8.2 behavior.
    cases = []
    texts = ['one two three\nfour five\nsix', 'abc\n\ndef', '日本語 テキスト\nかな', '  a\n  b\n  c']
    for text in texts:
        for keys in ['vlJ', 'VjJ', 'VJ', 'vjgJ', 'VGJ', 'vjJ.', 'vlrX', 'VrX', 'vjrX', 'v$rX', 'vlr日', 'vlrXu', 'VjrX.',
                     'vl~', 'vjU', 'VU', 'v$~', 'vlU.', 'vl~u', 'yiwwvep', 'yiwwvp', 'yyjVp', 'yiwjVp', 'yyjvlp',
                     '"ayiwjviw"ap', 'yiwwviwp""p', 'yiwwviwpu', 'ddVp', 'yyGVp', 'yy2jvlp', 'yiw$vp',
                     'yiwggVGp', 'yyggVGp', 'yiwwv2p', 'yyjV2p', 'v$U', 'vjoU', 'vjo~', 'Vjoo>', 'vlo$d', 'vjoJ',
                     'Vjoj>', 'vjgJ.', 'vlrxj0.', 'vjrXG.', 'yiwwvp0w.', 'yiwwviwpj0.']:
            cases.append((text, keys))
    return cases


def autoindent_cases():
    cases = []
    texts = ['    foo bar', '\tx', '  a\n\tb', 'none', '', '    ', '\t  mixed']
    for text in texts:
        for keys in ['ox\x1b', 'Ox\x1b', 'o\x1b', 'O\x1b', 'A\rx\x1b', 'A\r\x1b', 'A\r\ry\x1b', 'A\r\x1bjo\x1b',
                     'wi\rz\x1b', 'fbi\r\x1b', 'fbi \r\x1b', 'ccx\x1b', 'cc\x1b', 'Sx\x1b', 'jccx\x1b', '2ccx\x1b',
                     'ox\x1b.', 'oa\rb\x1bu', 'o\x1bix\x1b', 'ox\x7f\x1b', 'o\x7f\x1b', 'Ax\ry\x1b']:
            cases.append((text, ':set ai\r' + keys))
            if keys in ('ox\x1b', 'A\rx\x1b', 'Ox\x1b'):
                cases.append((text, ':set ai et ts=4\r' + keys))
                cases.append((text, ':set ai sw=2\r' + keys))
    return cases


def insert_key_cases():
    cases = []
    texts = ['foo bar', '    indented text', '', 'a.b(c) d', '日本語 テキスト', 'x\ty']
    for text in texts:
        for keys in ['A\x17\x1b', 'A\x17\x17\x1b', 'A one two\x17\x1b', 'A one two\x17\x17\x17\x1b', 'A x\x15\x1b',
                     'A x\x15\x15\x1b', 'Ax\x15\x1b', 'wi\x17\x1b', 'A\x17X\x1b.', 'A ab\x17\x1bj.', 'i\x17\x1b',
                     'A(x)\x17\x17\x1b', 'jA\x17\x1b', 'A\ry z\x17\x17\x1b', 'A\x14\x1b', 'A\x14\x14\x1b',
                     'A\x04\x1b', 'I\x14\x1b', 'I\x04\x1b', 'A0\x04\x1b', 'A^\x04\x1b', 'Ax\x14y\x1b', 'A\x14\x1b.',
                     'yiwA \x12"\x1b', 'yyA\x12"\x1b', '"ayiwo\x12a\x12a\x1b', 'A\x120\x1b', 'yiwA\x12\x12"\x1b',
                     'iab\x1bA\x12.\x1b', 'yiwA \x12"\x1bj.', 'A\x12z\x1b', 'A\x0f0X\x1b', 'i\x0f$X\x1b',
                     'A\x0fdbY\x1b', 'wi\x0fx\x1b', 'A\x0f:s/o/0/\rZ\x1b', 'iX\x0flY\x1b', 'A\x0fuZ\x1b',
                     ':set sw=4\rA\x14\x1b', ':set sw=4 et\rI\x14\x14\x04\x1b', ':set sw=2\r0i\x14\x1b',
                     ':set sts=4\rA\t\t\x1b', ':set sts=4\rA\t\t\x7f\x1b', ':set sts=4 et\rA\t\t\x7f\x7fZ\x1b',
                     ':set sts=4\rI\t\x7f\x1b', ':set sts=-1 sw=2\rA\t\tX\x1b', ':set sta sw=4\rI\t\t\x1b',
                     ':set sta sw=4\rI\t\t\x7f\x1b', ':set sta sw=4 et\rA\t\x1b', ':set sts=4\rA  \x7f\x1b',
                     ':set sts=4\rA\t \x7f\x7f\x1b', ':set sta sw=2 ts=8\rI\t\t\t\t\x7f\x1b',
                     ':set sw=4\rI\t\t0\x04X\x1bj.', ':set sw=4 et\rI^\x04X\x1bj.']:
            cases.append((text, keys))
    return cases


def completion_cases():
    cases = []
    texts = ['foo foobar food\nfo', 'fooa\nfoob\nfo\nfooc', 'alpha beta\nx ', 'only\nzz', '日本語 日本\n日', 'foo.bar fo',
             'foo foo foo\nf', 'Foo fox\nf', 'snake_case snake\nsn', 'x1 x2 x3\nx']
    for text in texts:
        for keys in ['GA\x0e\x1b', 'GA\x0e\x0e\x1b', 'GA\x0e\x0e\x0e\x1b', 'GA\x0e\x0e\x0e\x0e\x1b', 'GA\x10\x1b',
                     'GA\x10\x10\x1b', 'GA\x10\x10\x10\x10\x1b', 'GA\x0e\x10\x1b', 'GA\x0e\rX\x1b', 'GA\x0eX\x1b',
                     'GA\x0e\x05\x1b', 'GA\x0e\x19X\x1b', 'GA\x0e\x1bj.', 'GA\x0e\x1bu', 'GA \x0e\x1b', 'Go\x0e\x1b',
                     'GA\x0e\x0e\x1bo\x10\x1b', 'GA\x0e\x7f\x1b', 'GA\x0e \x0e\x1b', 'GA\x0e\x17\x1b',
                     ':set ic\rGA\x0e\x1b']:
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
    'boundary': boundary_cases,
    'comment': comment_cases,
    'section': section_cases,
    'paragraph': paragraph_cases,
    'screen': screen_cases,
    'ident': ident_cases,
    'object': object_cases,
    'scroll': scroll_cases,
    'shift': shift_cases,
    'increment': increment_cases,
    'reselect': reselect_cases,
    'replace': replace_cases,
    'visual': visual_cases,
    'autoindent': autoindent_cases,
    'insertkeys': insert_key_cases,
    'completion': completion_cases,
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
