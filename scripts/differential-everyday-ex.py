#!/usr/bin/env python3
"""Compare the everyday Ex editing commands (:sort, :join, :>, :<, :retab,
:mark, :k, :delmarks) against the reference Vim: text, cursor, registers and
marks after each key sequence. Usage: differential-everyday-ex.py [-j N]"""
import argparse
import os
import sys
from concurrent.futures import ProcessPoolExecutor

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ.setdefault('RV_DIFF_DRIVER', 'target/debug/examples/everyday-driver')
from differential import compare  # noqa: E402

WORDS = 'pear\napple\nFig\nbanana\napple\n  cherry\nBanana'
NUMBERS = 'item 10\nitem -3\nnone\nitem 2\nx 0x1F\n7 apples\n\nitem 2'
KEYED = 'b=2 zeta\na=10 alpha\nplain\nc=1 beta\nother\na=10 alpha'
CODE = 'fn main() {\n\tlet x = 1;\n        let y = 2;\n  \t  if x {\n\t\ty();\n\t}\n}'
JAPANESE = '日本\nあいう\nabc\n日本\n漢字'


def sort_cases():
    cases = []
    for text in [WORDS, NUMBERS, KEYED, JAPANESE, 'one', 'b\na']:
        for command in ['sort', 'sort!', 'sort i', 'sort u', 'sort! u', 'sort iu', 'sort n', 'sort! n',
                        'sort x', 'sort f', 'sort b', 'sort o', 'sort /=/', 'sort /\\d\\+/ r', 'sort /a/',
                        'sort! /=/', 'sort /\\a\\+/ r u', '2,5sort', '3,$sort!', '%sort n u',
                        'sort /=\\d\\+/', 'sort n /=/', 'sort q', 'sort /x', 'sort n x']:
            # A backwards range asks for confirmation: answer it.
            answer = 'y' if command.startswith('3,$') and text.count('\n') < 2 else ''
            cases.append((text, f':{command}\r{answer}'))
            cases.append((text, f'jj:{command}\r{answer}u'))
    cases.append((WORDS, 'jVjj:sort\r'))
    cases.append((WORDS, ':sort | 1,2j\r'))
    cases.append((WORDS, '/an\r:sort //\r'))
    return cases


def join_cases():
    cases = []
    texts = ['one\n  two\nthree\n\tfour\nfive)', 'a.\nb\n\nc\nd', 'x', '日本\n語\nです']
    for text in texts:
        for command in ['j', 'j!', '2j', '1,3j', '2,2j', '$j', 'j 3', 'j! 2', '2j 9', '%j', 'j 0', 'j x',
                        '3,1j', '1;+2j']:
            answer = 'y' if command == '3,1j' else ''
            cases.append((text, f':{command}\r{answer}'))
            cases.append((text, f'j$:{command}\r{answer}u'))
    return cases


def shift_cases():
    cases = []
    text = 'a\n  b\n\tc\n\nd'
    for options in ['', ':set sw=2\r', ':set sw=4 et\r', ':set sw=3 sr\r', ':set sw=0 ts=4\r']:
        for command in ['>', '<', '>>', '<<', '2>', '%>', '%<', '2,4>', '> 3', '<< 2', '>>>', '3,2>',
                        '$> 9', '>x']:
            answer = 'y' if command == '3,2>' else ''
            cases.append((text, f'{options}:{command}\r{answer}'))
            cases.append((text, f'{options}j:{command}\r{answer}u'))
    cases.append((text, 'Vj:>\r'))
    return cases


def alignment_cases():
    text = 'title\n 日本  \n  a\tb\tc\n\t\nlong unbroken line\ne\u0301'
    cases = []
    for command in ['left', 'left 3', 'center', 'center 7', 'right', 'right 9']:
        for prefix in ['', '2,5', '%']:
            for suffix in ['', 'u']:
                cases.append((text, f':set ts=4 tw=16 et\rjj:{prefix}{command}\r{suffix}'))
    for selection in ['llVjj', 'jjllVkk', 'lvjj']:
        for action in ['ri 16\r', 'ce 16\ru', '\x1b']:
            cases.append((text, f'{selection}:{action}'))
    return cases


def retab_cases():
    cases = []
    for options in ['', ':set et\r', ':set ts=4\r', ':set ts=4 et\r', ':set ts=2\r']:
        for command in ['retab', 'retab!', 'retab 4', 'retab! 4', 'retab 2', 'retab! 3', '2,4retab',
                        'retab 0', 'retab x']:
            cases.append((CODE, f'{options}:{command}\r'))
            cases.append((CODE, f'{options}3j:{command}\ru'))
    cases.append(('a  \tb  c\t\td', ':set et\r:retab!\r'))
    cases.append(('a  \tb  c\t\td', ':retab! 4\r'))
    cases.append(('日本\tx', ':retab 3\r'))
    for text in ['e\u0301\tX', 'e\u0301 \u0301\tX', 'a\u0301\u0302  \tb']:
        for command in [':set et\r:retab\r', ':retab 4\r', ':retab! 4\r', ':set et\r:retab! 3\r']:
            cases.append((text, command))
    return cases


def mark_cases():
    cases = []
    text = 'first\n  second\nthird\nfourth'
    for command in ['mark a', '3mark b', 'ma c', 'k d', 'kd', '2ka', '$k z', "'akb", 'mark 1', 'mark',
                    'mark ab', 'k']:
        cases.append((text, f'jw:{command}\r'))
    for command in ['delmarks a', 'delm a b', 'delmarks a-c', 'delmarks!', 'delmarks', 'delm! a',
                    'delmarks c-a', 'delmarks x']:
        cases.append((text, f'majmbjmcgg:{command}\r'))
        cases.append((text, f"majmbjmc:{command}\r'b"))
    return cases


GROUPS = {'sort': sort_cases, 'join': join_cases, 'shift': shift_cases, 'retab': retab_cases,
          'mark': mark_cases, 'alignment': alignment_cases}


def run(case):
    group, (text, keys) = case
    try:
        compare(text, keys)
    except Exception as error:  # noqa: BLE001
        return f'[{group}] {text!r} {keys!r}: {error}'
    return None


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
        print(failure[:4000])
    print(f'{len(cases) - len(failures)}/{len(cases)} matched ({", ".join(groups)})')
    sys.exit(1 if failures else 0)


if __name__ == '__main__':
    main()
