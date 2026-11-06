#!/usr/bin/env python3
"""元の差分入力を保持し、同じ不一致を起こす短いキー列と全状態を報告する。"""
import argparse
import json
import os
from pathlib import Path
import sys
import tempfile
sys.dont_write_bytecode = True
from differential import compare, vim_state


def minimize_items(items, interesting):
    current = list(items)
    if interesting([]):
        return []
    partitions = 2
    while current:
        width = (len(current) + partitions - 1) // partitions
        for start in range(0, len(current), width):
            candidate = current[:start] + current[start+width:]
            if interesting(candidate):
                current = candidate
                partitions = max(2, partitions - 1)
                break
        else:
            if partitions >= len(current):
                break
            partitions = min(len(current), partitions * 2)
    return current


def at_path(value, path):
    for key in path:
        if not isinstance(value, dict) or key not in value:
            return None
        value = value[key]
    return value


class BudgetExhausted(Exception):
    pass


def run(arguments):
    row = json.loads(arguments.case.read_text())
    original = row.get('case', row)
    initial = original['initial']
    original_keys = original['keys']
    registers = original.get('initial_registers', [])
    marks = original.get('initial_marks', [])
    observed_marks = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]<>.^"\'`'
    path = [part.replace('~1', '/').replace('~0', '~') for part in arguments.path.lstrip('/').split('/')]
    suffix = '\x1b\x1b' if original_keys.endswith('\x1b\x1b') else ''
    prefix = original_keys[:-len(suffix)] if suffix else original_keys
    observations = {}
    units = row.get('atoms', list(prefix))
    if ''.join(units) != prefix:
        raise AssertionError('atom列と元のキー列が一致しない')
    best = list(units)

    def observe(keys):
        if keys in observations:
            return observations[keys]
        if len(observations) >= arguments.max_evaluations:
            raise BudgetExhausted()
        try:
            compare(initial, keys, initial_marks=marks, initial_registers=registers,
                    observed_registers='.:/', observed_marks=observed_marks)
            result = {'status': 'MATCH'}
        except AssertionError as error:
            detail = error.args[0] if error.args and isinstance(error.args[0], dict) else {'error': str(error)}
            if 'driver_exit' in detail:
                result = {'status': 'CRASH', 'detail': detail}
            elif 'vim' in detail and 'rust-vim' in detail:
                result = {'status': 'MISMATCH', 'detail': detail}
            else:
                result = {'status': 'INCONCLUSIVE', 'detail': detail}
        except Exception as error:
            result = {'status': 'INCONCLUSIVE', 'detail': {'error': str(error)}}
        observations[keys] = result
        return result

    baseline = observe(original_keys)
    if baseline['status'] == 'MISMATCH' and row.get('state') is not None:
        if baseline['detail']['vim'] != row['state']:
            raise AssertionError('保存したnative状態と現在の観測が異なるため縮小しない')
    if baseline['status'] not in ['MISMATCH', 'CRASH']:
        raise AssertionError({'reason': '元の不一致を再現できない', 'observation': baseline})
    if baseline['status'] == 'MISMATCH' and at_path(baseline['detail']['vim'], path) == at_path(baseline['detail']['rust-vim'], path):
        raise AssertionError('指定pathに元の不一致がない')

    def interesting(items):
        nonlocal best
        candidate = ''.join(items)
        result = observe(candidate + suffix)
        if baseline['status'] == 'CRASH':
            matches = result['status'] == 'CRASH' and result['detail']['driver_exit'] == baseline['detail']['driver_exit']
        else:
            matches = result['status'] == 'MISMATCH' and at_path(result['detail']['vim'], path) != at_path(result['detail']['rust-vim'], path)
        if matches and len(items) < len(best):
            best = list(items)
        return matches

    exhausted = False
    try:
        best = minimize_items(units, interesting)
    except BudgetExhausted:
        exhausted = True
    minimized_keys = ''.join(best) + suffix
    minimal = not exhausted
    if minimal:
        try:
            for index in range(len(best)):
                candidate = best[:index] + best[index+1:]
                result = observe(''.join(candidate) + suffix)
                if result['status'] == 'INCONCLUSIVE' or interesting(list(candidate)):
                    minimal = False
        except BudgetExhausted:
            exhausted = True
            minimal = False
    minimized_keys = ''.join(best) + suffix
    minimized = observations[minimized_keys]
    if minimized['status'] == 'CRASH':
        with tempfile.TemporaryDirectory(prefix='rust-vim-minimized-native-') as directory:
            minimized['native_state'] = vim_state(initial, minimized_keys, Path(directory),
                initial_marks=marks, initial_registers=registers,
                observed_registers='.:/', observed_marks=observed_marks)
    report = {
        'original': row, 'original_observation': baseline, 'target_path': arguments.path,
        'granularity': 'generated_atoms' if 'atoms' in row else 'unicode_codepoints',
        'fixed_suffix': suffix, 'minimized_case': {**original, 'keys': minimized_keys},
        'minimized_observation': minimized, 'evaluations': len(observations),
        'inconclusive': sum(item['status'] == 'INCONCLUSIVE' for item in observations.values()),
        'budget_exhausted': exhausted, 'one_minimal_with_fixed_suffix': minimal,
        'observations': [{'keys': keys, **result} for keys, result in observations.items()],
    }
    arguments.output.write_text(json.dumps(report, ensure_ascii=False, indent=2))
    print(f'minimized {len(original_keys)} -> {len(minimized_keys)} keys; {len(observations)} evaluations; one-minimal={minimal}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--case', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--driver', type=Path, required=True)
    parser.add_argument('--path', default='/text')
    parser.add_argument('--max-evaluations', type=int, default=200)
    args = parser.parse_args()
    os.environ['RV_DIFF_DRIVER'] = str(args.driver.resolve())
    run(args)
