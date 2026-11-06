#!/usr/bin/env python3
"""原バイトを含む本文のマーク・履歴・モーションをVimと全状態比較する。"""
import subprocess
import sys
sys.dont_write_bytecode = True
from differential import compare

if __name__ == '__main__':
    version = subprocess.check_output(['vim', '--version'], text=True).splitlines()[0]
    assert version.startswith('VIM - Vi IMproved 8.2 '), version
    count = 0
    for initial in ['abcdef', 'abcdef\n01234567890123456789']:
        marks = [['a', 0, 0], ['b', 0, 1], ['c', 0, 2], ['d', 0, 4],
                 ['e', len(initial.split('\n')) - 1, 4]]
        for base in ['"xp', 'qaix\x7fY\x1bq"ap', 'qai\u0080kb\x1bq"ap']:
            for suffix in ['', 'u', 'u\x12', '0x', '0xxxx', 'Gdd', 'Gddu', '0wdiw', 'j', 'lj', 'j0k', 'jk']:
                compare(initial, base + suffix, initial_marks=marks,
                        initial_registers=[['x', '日', 'v']], observed_registers='.:/')
                count += 1
    print(f'raw differential: {count} complete editor states matched Vim 8.2 (raw/literal bytes, marks, undo and motion widths)')
