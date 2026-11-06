#!/usr/bin/env python3
"""Vim 8.2の大文字・数字マークと履歴を全状態比較する。"""
import json
from pathlib import Path
import sys
sys.dont_write_bytecode = True
from differential import compare


def cases():
    result = []
    for text in ['abc def\n  second\nlast', '日本語\n a éz\nlast', '\t abc\n\nlong last', '']:
        for name in ['A', 'Z', '0', '9']:
            for suffix in ['G`', "G'", 'ddG`', 'dduG`', 'ddu\x12G`', '0xxG`', '0xxuG`', 'ggd`', "ggd'", 'ggy`', 'ggc`']:
                ending = 'Q\x1b' if suffix == 'ggc`' else ''
                result.append((text, 'jllm' + name + suffix + name + ending + '\x1b'))
    for name in 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789':
        result.append(('abc def\n  next', 'llm' + name + 'j0`' + name + '\x1b'))
    return result


if __name__ == '__main__':
    failures = []
    inputs = cases()
    for index, (initial, keys) in enumerate(inputs):
        try:
            compare(initial, keys, observed_registers='.:/', observed_marks='ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789')
        except Exception as error:
            failures.append({'initial': initial, 'keys': keys, 'error': str(error)})
            print(index, repr(keys), str(error), flush=True)
    Path('/tmp/rust-vim-file-mark-failures.json').write_text(json.dumps(failures, ensure_ascii=False))
    print(f'{len(inputs)-len(failures)}/{len(inputs)} full states matched', flush=True)
    assert not failures
