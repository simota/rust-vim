#!/usr/bin/env python3
"""Random differential fuzzing of the everyday Normal, Visual and Insert vocabulary.

Each case is a random initial text and a sequence of key "atoms" drawn from
the vocabulary README.md claims, compared with the reference Vim through
scripts/differential.py: text, cursor, all registers including ". : /", the
lowercase marks and the special marks [ ] < > . ^ " ' `. Mismatches are
written to target/differential-fuzz/<seed>-<index>.json and, with
--minimize, reduced by dropping atoms, initial registers and lines.

Usage: differential-fuzz.py [--seed N] [--count N] [--workers N] [--minimize]
       differential-fuzz.py --replay FILE...   (re-check saved mismatches)
The driver is RV_DIFF_DRIVER (default target/debug/examples/everyday-driver);
`vim` on PATH must be the pinned 8.2.3995 (scripts/check-vim-reference.py).
"""
import argparse
import json
import os
import random
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ.setdefault('RV_DIFF_DRIVER', 'target/debug/examples/everyday-driver')
from differential import compare  # noqa: E402

MARKS = "[]<>.^\"'`"
INITIALS = [
    '', 'abc def\n  second\nlast', 'one two.three\n\n four five\nend',
    '日本語 カタカナ\n a b\nlast', '\t abc\n\nlong last',
    'pre "one two" tail\nx (a(b)c) y\nend', '(\n  a\n  )\n"hello" world',
    'ab cd ef\ngh ij kl\nmn op qr\nlast', 'x 0x1f -7 abc9\nfoo-bar 12\n\n',
    'if (a) {\n\tb[1] = <c>;\n}\n\npara two\nline', "it's 'q' `r` x\n  y z",
    'a\tb\tc\n  \t d\n\n\n end  ', 'é ü ñ\nça va\n日本 語',
]
MOTIONS = ['h', 'j', 'k', 'l', '0', '^', '$', 'w', 'b', 'e', 'W', 'B', 'E', 'ge', 'gE', 'gg', 'G', ' ',
           '%', '}', '{', 'H', 'M', 'L', 'fa', 'Fa', 'ta', 'Tb', ';', ',', 'f ', 't)', '|', '\r',
           '*', '#', 'n', 'N', "'a", '`a']
OBJECTS = ['iw', 'aw', 'iW', 'aW', 'i"', 'a"', "i'", "a'", 'i`', 'a`', 'i(', 'a(', 'i[', 'a[', 'i{', 'a{',
           'i<', 'a<', 'ip', 'ap', 'ib', 'aB']
TEXTS = ['X', '日', 'one two', 'Q\rZ', '\tY', 'a\x7fb', '"xy"', '(p)', ' ', 'w\x17z', 'k\x15m', '\x14', '\x04',
         'ab\x0e', '\x12a', '\x12"', '\x0fx', '\x0f0']
OPERATORS = ['d', 'c', 'y', '>', '<', 'g~', 'gu', 'gU']


def number(rng):
    return rng.choice(['', '', '', '2', '3', '10'])


def motion(rng):
    name = rng.choice(MOTIONS)
    return ('' if name == '0' else number(rng)) + name


def atom(rng, family):
    if family == 0:
        return motion(rng)
    if family == 1:
        entry = rng.choice(['i', 'a', 'I', 'A', 'o', 'O', 'gi', 'R', 'S', 'C', 's'])
        return number(rng) + entry + rng.choice(TEXTS) + '\x1b'
    if family == 2:
        op = rng.choice(OPERATORS)
        target = rng.choice(MOTIONS + OBJECTS + ['op'])
        if target == 'op':
            target = op[-1]
        register = rng.choice(['', '', '"a', '"A', '"_', '"1'])
        tail = rng.choice(TEXTS) + '\x1b' if op == 'c' else ''
        return register + number(rng) + op + ('' if target == '0' else number(rng)) + target + tail
    if family == 3:
        register = rng.choice(['', '"a', '"0', '"1', '"-', '"2'])
        return register + number(rng) + rng.choice(['p', 'P', 'x', 'X', 'D', 'Y', 'J', 'gJ', '~', '\x01', '\x18'])
    if family == 4:
        prefix = number(rng) + rng.choice(['v', 'V'])
        extension = ''.join(motion(rng) for _ in range(rng.randrange(3)))
        extension += rng.choice(['', '', 'o', 'O', *OBJECTS])
        op = rng.choice(['d', 'c', 'y', 'x', 'J', 'gJ', '~', 'u', 'U', 'r*', 'p', 'P', '>', '<', '\x1b',
                         ':s/a/Q/\r'])
        tail = rng.choice(['Z', '日', 'a\rb', '']) + '\x1b' if op == 'c' else ''
        return prefix + extension + op + tail
    if family == 5:
        name = rng.choice('abzAZ')
        jump = rng.choice(["'", '`']) + rng.choice(name + '[]<>.^\'`')
        return 'm' + name + motion(rng) + jump + rng.choice(['', 'd`' + name, "y'" + name])
    if family == 6:
        return number(rng) + rng.choice(['.', 'u', '\x12', 'g-', 'g+', 'gv'])
    if family == 7:
        body = rng.choice(['x', 'iX\x1b', 'a日\x1b', 'dd', 'vld', 'oQ\x1b', 'wcwZ\x1b', '\x01', 'f d;'])
        return 'qa' + body + 'q' + number(rng) + '@a' + rng.choice(['', '@@', '.'])
    if family == 8:
        return number(rng) + rng.choice(['rQ', 'r日', 'r\r', 'sX\x1b', 'R日本\x7f\x7f\x1b', 'Rab\rc\x1b', 'xp',
                                         'ddp', '>>', '<<', '\x05', '\x19', 'zt', 'zz', '\x06', '\x02',
                                         '\x04', '\x15', '\x0f', '\t'])
    return rng.choice([':s/o/0/g\r', '&', 'g&', 'g~~', 'gUU', 'guu', 'J.', 'Ix\x1bj.', '/a\r', '?o\r',
                       'd/e\r', 'cnX\x1b', ':2d\r', ':m0\r', ':t.\r', ':j\r', ':>\r'])


def make_case(rng):
    atoms = ['\x1b' + atom(rng, rng.randrange(10)) + '\x1b' for _ in range(rng.randrange(1, 6))]
    registers = rng.choice([[], [], [('b', '日x\nq', '\x163')], [('a', 'ab\ncd', 'v')], [('a', 'one\n', 'V')]])
    return case_of(rng.choice(INITIALS), atoms, registers)


def case_of(initial, atoms, registers):
    return {'initial': initial, 'atoms': atoms, 'keys': ''.join(atoms) + '\x1b\x1b',
            'initial_registers': registers}


def run(case):
    compare(case['initial'], case['keys'], initial_registers=case['initial_registers'],
            observed_registers='.:/', observed_marks=MARKS)


def fails(case, tries=2):
    """True when every try mismatches; pty timing can make a single run flaky."""
    for _ in range(tries):
        try:
            run(case)
            return False
        except Exception:  # noqa: BLE001 - any mismatch or driver failure counts
            pass
    return True


def minimize(case):
    initial, atoms, registers = case['initial'], list(case['atoms']), case['initial_registers']
    index = 0
    while index < len(atoms):
        trial = atoms[:index] + atoms[index + 1:]
        if trial and fails(case_of(initial, trial, registers)):
            atoms = trial
        else:
            index += 1
    if registers and fails(case_of(initial, atoms, [])):
        registers = []
    lines = initial.split('\n')
    index = 0
    while len(lines) > 1 and index < len(lines):
        trial = lines[:index] + lines[index + 1:]
        if fails(case_of('\n'.join(trial), atoms, registers)):
            lines = trial
        else:
            index += 1
    return case_of('\n'.join(lines), atoms, registers)


def detail(error):
    return error.args[0] if error.args and isinstance(error.args[0], dict) else {'error': repr(error)}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--seed', type=int, default=1)
    parser.add_argument('--count', type=int, default=200)
    parser.add_argument('--workers', type=int, default=8)
    parser.add_argument('--minimize', action='store_true')
    parser.add_argument('--replay', nargs='+', type=Path)
    parser.add_argument('--output', type=Path, default=Path('target/differential-fuzz'))
    args = parser.parse_args()
    if args.replay:
        failed = 0
        for path in args.replay:
            case = json.loads(path.read_text())['case']
            status = 'MISMATCH' if fails(case, tries=1) else 'match'
            failed += status == 'MISMATCH'
            print(f'{status} {path}', flush=True)
        sys.exit(1 if failed else 0)
    rng = random.Random(args.seed)
    cases = [make_case(rng) for _ in range(args.count)]
    args.output.mkdir(parents=True, exist_ok=True)
    mismatches = []
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        futures = [pool.submit(run, case) for case in cases]
        for index, (case, future) in enumerate(zip(cases, futures)):
            try:
                future.result()
            except Exception as error:  # noqa: BLE001
                path = args.output / f'{args.seed}-{index:05}.json'
                path.write_text(json.dumps({'case': case, 'failure': detail(error)}, ensure_ascii=False, indent=1))
                mismatches.append((path, case))
                print(f'MISMATCH {path}: {case["initial"]!r} {case["keys"]!r}', flush=True)
            if (index + 1) % 100 == 0:
                print(f'{index + 1}/{len(cases)} cases, {len(mismatches)} mismatches', flush=True)
    if args.minimize and mismatches:
        def reduce(item):
            path, case = item
            reduced = minimize(case) if fails(case) else None
            row = json.loads(path.read_text())
            row['minimized'] = reduced
            path.write_text(json.dumps(row, ensure_ascii=False, indent=1))
            return path, reduced
        with ThreadPoolExecutor(max_workers=max(1, args.workers // 2)) as pool:
            for path, reduced in pool.map(reduce, mismatches):
                shown = 'not reproduced' if reduced is None else f'{reduced["initial"]!r} {reduced["keys"]!r}'
                print(f'MINIMIZED {path}: {shown}', flush=True)
    print(f'differential fuzz: seed={args.seed} cases={len(cases)} mismatches={len(mismatches)}', flush=True)
    sys.exit(1 if mismatches else 0)


if __name__ == '__main__':
    main()
