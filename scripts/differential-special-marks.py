#!/usr/bin/env python3
"""特殊マーク、PC mark、operator、historyの全状態比較。"""
import json
from pathlib import Path
import sys
sys.dont_write_bytecode = True
from differential import compare
MARKS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]<>.^"\'`'
TEXT = 'abc def\n  second\nlast'


def cases():
    result = []
    for keys in ['', 'll', 'G', 'jG', 'jgg', "jllm'G``", "jllm`G''", 'llmaG`a', "llmaG'a", 'jllmAG`A', "jllmAG'A", 'jllm1G`1']:
        result.append((TEXT, keys + '\x1b'))
    for name in ['a', 'A', '1', '[', ']', '<', '>', '"', "'", '`']:
        for suffix in ['dd', 'ddu', 'dd u\x12', '0xx', '0xxu']:
            result.append((TEXT, 'jllm' + name + suffix + '\x1b'))
    for keys in ['iXY\x1b', 'aXY\x1b', 'AXY\x1b', 'oXY\x1b', 'jllx', 'jllxx', 'jdd', 'jyy', 'jllp', 'jllrQ', 'jllcwQ\x1b', 'jllvld', 'jllVd', 'jllxu', 'jllxuh', 'iXY\x1bu', 'jllm"G', 'jllm.', 'jllm^']:
        result.append((TEXT, keys + '\x1b'))
    for text in [TEXT, '日本語\n a éz\nlast', '\t abc\n\nlong last', '']:
        for prefix in ['', 'll', 'jll']:
            for edit in ['', 'x', 'dd', 'yy', 'yyp', 'iQ\x1b', 'cwQ\x1b', 'vld', 'Vd', 'rQ', '2rQ', 'r\r']:
                for suffix in ['', 'u', 'u\x12']:
                    result.append((text, prefix + edit + suffix + '\x1b'))
        for prefix in ['', '$']:
            for operator in ['', 'd', 'y', 'c']:
                for count in ['', '2', '9']:
                    result.append((text, prefix + count + operator + ' ' + ('Q\x1b' if operator == 'c' else '') + '\x1b'))
    return result


if __name__ == '__main__':
    failures = []
    inputs = cases()
    for index, (initial, keys) in enumerate(inputs):
        try:
            compare(initial, keys, observed_registers='.:/', observed_marks=MARKS)
        except Exception as error:
            failures.append({'initial': initial, 'keys': keys, 'error': str(error)})
            print(index, repr(keys), str(error), flush=True)
        if (index + 1) % 100 == 0:
            print(f'special marks: {index+1}/{len(inputs)} states observed', flush=True)
    Path('/tmp/rust-vim-special-mark-failures.json').write_text(json.dumps(failures, ensure_ascii=False))
    print(f'{len(inputs)-len(failures)}/{len(inputs)} full states matched', flush=True)
    assert not failures
