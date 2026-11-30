#!/usr/bin/env python3
"""固定シードで生成したM2編集10,000入力をVim 8.2と比較する。"""
from concurrent.futures import ThreadPoolExecutor
import argparse
import hashlib
import json
import os
import subprocess
from pathlib import Path
import random
import sys
sys.dont_write_bytecode = True
from differential import compare

SEED = 0x5256494D2026
COUNT = 10_000
VERSION = 2
CASE_ATOMS = {}
MARKS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]<>.^"\'`'
INITIALS = ['', 'abc def\n  second\nlast', 'one two.three\n\n four five\nend', '日本語 カタカナ\n a b\nlast', '\t abc\n\nlong last', 'pre "one two" tail\nx (a(b)c) y\nend', '(\n  a\n  )\n"hello" world', 'ab cd ef\ngh ij kl\nmn op qr\nlast']
MOTIONS = ['h', 'j', 'k', 'l', '0', '^', '$', 'w', 'b', 'e', 'gg', 'G', ' ']
OBJECTS = ['iw', 'aw', 'i"', 'a"', 'i(', 'a(']
NAMES = 'abczAZ019[]<>"\'`'
TEXTS = ['X', '日', 'one', 'Q\rZ', '\tY', 'a\x7fb', '"xy"', '(p)']


def number(rng):
    return rng.choice(['', '', '2', '3'])


def atom(rng, family):
    if family == 0:
        motion = rng.choice(MOTIONS)
        return ('' if motion == '0' else number(rng)) + motion
    if family == 1:
        return number(rng) + rng.choice(['i', 'a', 'I', 'A', 'o', 'O']) + rng.choice(TEXTS) + '\x1b'
    if family == 2:
        op = rng.choice('dcy')
        target = rng.choice(MOTIONS + OBJECTS + [op])
        register = rng.choice(['', '', '"a', '"b', '"_', '"1'])
        return register + number(rng) + op + ('' if target == '0' else number(rng)) + target + ('\x1bi' + rng.choice(TEXTS) + '\x1b' if op == 'c' else '')
    if family == 3:
        register = rng.choice(['', '"a', '"b', '"0', '"1', '"-'])
        return register + number(rng) + rng.choice(['p', 'P', 'x', 'X'])
    if family == 4:
        prefix = number(rng) + rng.choice(['v', 'V'])
        extension = ''
        for _ in range(rng.randrange(3)):
            motion = rng.choice(MOTIONS)
            extension += ('' if motion == '0' else number(rng)) + motion
        extension += rng.choice(['', '', *OBJECTS])
        op = rng.choice(['d', 'c', 'y', '\x1b'])
        register = rng.choice(['', '"a', '"b', '"_']) if op != '\x1b' else ''
        return prefix + extension + register + op + ('\x1bi' + rng.choice(TEXTS) + '\x1b' if op == 'c' else '')
    if family == 5:
        return 'm' + rng.choice(NAMES) + rng.choice(MOTIONS) + rng.choice(["'", '`']) + rng.choice(NAMES + '.^')
    if family == 6:
        return number(rng) + rng.choice(['.', 'u', '\x12', 'g-', 'g+'])
    if family == 7:
        name = rng.choice('ac')
        body = rng.choice(['x', 'iX\x1b', 'a日\x1b', 'dd', 'vld', 'oQ\x1b'])
        return 'q' + name + body + 'q' + number(rng) + '@' + name
    if family == 8:
        return number(rng) + rng.choice(['rQ', 'r日', 'r\r', 'sX\x1b'])
    return 'qaiX\x7fY\x1bq"ap'


def cases():
    rng = random.Random(SEED)
    result = []
    seen = set()
    while len(result) < COUNT:
        family = len(result) % 10
        initial = rng.choice(INITIALS)
        atoms = ['\x1b' + atom(rng, family) + '\x1b']
        atoms.extend('\x1b' + atom(rng, rng.randrange(10)) + '\x1b' for _ in range(rng.randrange(1, 5)))
        keys = ''.join(atoms) + '\x1b\x1b'
        registers = rng.choice([[], [], [('b', '日x\nq', '\x163')], [('a', 'ab\ncd', 'v')], [('a', 'one\n', 'V')]])
        case = {'initial': initial, 'keys': keys, 'initial_registers': registers, 'family': family}
        identity = json.dumps(case, ensure_ascii=False, sort_keys=True)
        if identity in seen:
            continue
        seen.add(identity)
        CASE_ATOMS[len(result)] = atoms
        result.append(case)
    return result


def report_failure(index, case, error, directory=Path('target/differential-generated')):
    directory.mkdir(parents=True, exist_ok=True)
    detail = error.args[0] if error.args and isinstance(error.args[0], dict) else {'error': str(error)}
    row = {'index': index, 'case': case, 'failure': detail}
    if index in CASE_ATOMS and ''.join(CASE_ATOMS[index]) + '\x1b\x1b' == case['keys']:
        row['atoms'] = CASE_ATOMS[index]
    pointer = '/text'
    if 'vim' in detail and 'rust-vim' in detail:
        row['state'] = detail['vim']
        for field in ['text', 'cursor', 'registers', 'marks']:
            expected = detail['vim'][field]
            actual = detail['rust-vim'].get(field)
            if expected != actual:
                pointer = '/' + field
                if isinstance(expected, dict) and isinstance(actual, dict):
                    name = next(name for name in expected if expected[name] != actual.get(name))
                    pointer += '/' + name.replace('~', '~0').replace('/', '~1')
                break
    source = directory / f'case-{index:05}.json'
    report = directory / f'minimized-{index:05}.json'
    source.write_text(json.dumps(row, ensure_ascii=False, indent=2))
    driver = Path(os.environ.get('RV_DIFF_DRIVER', 'target/debug/examples/diff-driver')).resolve()
    command = [sys.executable, str(Path(__file__).with_name('minimize-differential.py')),
               '--case', str(source), '--output', str(report), '--driver', str(driver), '--path', pointer]
    subprocess.run(command, check=True)
    print(f'generated M2 mismatch: {source}; full-state minimized report: {report}', flush=True)


def selected_cases(fixtures, shard_index, shard_count):
    if not 1 <= shard_count <= len(fixtures):
        raise ValueError(f'case shard count must be between 1 and {len(fixtures)}')
    if not 0 <= shard_index < shard_count:
        raise ValueError('case shard index must be >= 0 and < case shard count')
    return [(index, case) for index, case in enumerate(fixtures) if index % shard_count == shard_index]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--case-shard-index', type=int, default=0)
    parser.add_argument('--case-shard-count', type=int, default=1)
    parser.add_argument('--workers', type=int, default=4)
    parser.add_argument('--list-cases', action='store_true', help='選択されたcase IDをJSONで出力する')
    args = parser.parse_args()
    if args.workers < 1:
        parser.error('workers must be positive')
    # Always generate the complete corpus first: slicing must never change the
    # random stream, CASE_ATOMS indexes, or the reproducible corpus digest.
    fixtures = cases()
    assert len(fixtures) == COUNT
    try:
        selected = selected_cases(fixtures, args.case_shard_index, args.case_shard_count)
    except ValueError as error:
        parser.error(str(error))
    if args.list_cases:
        print(json.dumps([index for index, _ in selected]))
        return
    digest = hashlib.sha256(json.dumps(fixtures, ensure_ascii=False, sort_keys=True).encode()).hexdigest()
    print(f'generated M2: seed={SEED}, cases={COUNT}, sha256={digest}', flush=True)
    failure = None
    with ThreadPoolExecutor(max_workers=args.workers) as executor:
        futures = [executor.submit(compare, case['initial'], case['keys'],
                                   initial_registers=case['initial_registers'],
                                   observed_registers='.:/', observed_marks=MARKS)
                   for _, case in selected]
        for position, ((index, case), future) in enumerate(zip(selected, futures), 1):
            try:
                future.result()
            except Exception as error:
                failure = index, case, error
                for pending in futures:
                    pending.cancel()
                break
            if position % 100 == 0:
                print(f'generated M2: {position}/{len(selected)} full states matched (case {index})', flush=True)
    if failure is not None:
        index, case, error = failure
        report_failure(index, case, error)
        raise error
    print(f'generated M2: {len(selected)}/{COUNT} full states matched; '
          f'case shard {args.case_shard_index + 1}/{args.case_shard_count}', flush=True)


if __name__ == '__main__':
    main()
