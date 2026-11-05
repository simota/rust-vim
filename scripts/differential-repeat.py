#!/usr/bin/env python3
"""カウント付きInsertと変更の反復を固定Vimの全状態へ照合する。"""
import subprocess
import sys
sys.dont_write_bytecode = True
from differential import compare


def cases():
    result = [(initial, str(count) + entry + body + '\x1b' + suffix, None)
              for initial in ['', 'abcdef', 'one two\n short\nxyz', '日本語\nabc']
              for count in [1, 2, 3]
              for entry in ['i', 'a', 'I', 'A', 'o', 'O']
              for body in ['', 'X', 'ab\x7f', 'X\rY']
              for suffix in ['', '.', '2.', 'u.', '.u\x12']]
    result += [(initial, prefix + op + target + ('XY\x1b' if op == 'c' else '') + suffix, None)
               for initial in ['abcdef one two three four five', 'one two\nshort\nxyz', '日本語 abc\nひらがな']
               for prefix in ['', 'l']
               for op in ['d', 'c']
               for target in ['w', 'b', '$', 'iw', 'aw', 'i"', 'i(']
               for suffix in ['.', '2.', 'u.']]
    words = 'one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen'
    result += [(words, keys, None) for keys in ['2d3w3.', '2d3w.', '2dw3.', 'iX\x1bi\x1b.',
                'iX\x1byy.', 'iX\x1bdi".', 'iX\x1b"%x.']]
    result += [('one\n', 'iX\x1bGx.', None)]
    result += [('abcdef', keys, [['1', 'A', 'v'], ['2', 'B', 'v'], ['3', 'C', 'v']])
               for keys in ['"1p.', '"1p..', '"1p"a.']]
    result += [('abcdef', keys, None) for keys in ['iXY\x1b".p.', 'iXY\x1b".2p.', '2oX\x1b.', '2O\x1b.']]
    result += [(initial, prefix + op + target + ('XY\x1b' if op == 'c' else '') + suffix, None)
               for initial in ['one "two" "three" tail', '(one) (two) tail', 'one () "" tail', 'one (two (three)) tail']
               for prefix in ['', 'w', 'ww']
               for op in ['d', 'c']
               for target in ['iw', 'aw', 'i"', 'a"', 'i(', 'a(']
               for suffix in ['.', '2.', 'u.']]
    result += [(initial, keys, [['a', text, kind], ['1', text, kind], ['2', 'B', 'v'], ['3', 'C', 'v']])
               for initial in ['', 'abcdef\nxyz']
               for text, kind in [('XY', 'v'), ('X\nY\n', 'V'), ('X\nY', '\x162')]
               for keys in ['"ap..', '"aP2.', '"1p..', '"a2p3.', '"Ap.']]
    result += [('abcdef', keys, None) for keys in ['iXY\x1b".2P.', '3iXY\x1b".p.',
                'iabc\x7f\x1b".2p2.', ':foo\r":2p.', 'iXY\x1b0"_p.', 'iXY\x1b"%dd.']]
    result += [(initial, 'iXY\x1b' + prefix + '"' + register + op + target
                + ('Z\x1b' if op == 'c' else '') + suffix, None)
               for initial in ['abcdef', '  abcdef\nsecond', '日本語\nひらがな']
               for prefix in ['', 'll']
               for register in ['%', '.', ':', '/']
               for op in ['d', 'c', 'y']
               for target in [op, 'b', '$', 'iw', 'i(']
               for suffix in ['.\x1b', '2.\x1b']]
    result += [(initial, '"' + register + op + target + 'ab\x7f\x7f\x1b' + suffix, None)
               for initial, target in [('()', 'i('), ('""', 'i"'), ('', 'c'), ('\n', '$')]
               for register in ['%', '.', ':', '/']
               for op in ['c']
               for suffix in ['.x\x1b', '.iQ\x1b', '2.x\x1b']]
    return result


if __name__ == '__main__':
    version = subprocess.check_output(['vim', '--version'], text=True).splitlines()[0]
    assert version.startswith('VIM - Vi IMproved 8.2 '), version
    fixtures = cases()
    for initial, keys, registers in fixtures:
        marks = [['a', 0, 0], ['b', len(initial.split('\n')) - 1, 0]]
        compare(initial, keys, initial_registers=registers, initial_marks=marks, observed_registers='.:/')
    print(f'repeat differential: {len(fixtures)} complete editor states matched Vim 8.2 (insert counts, change replay, count replacement and registers)')
