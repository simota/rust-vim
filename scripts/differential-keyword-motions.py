#!/usr/bin/env python3
"""Latin1既定分類の反例を移動・編集・text objectの全状態で比較する。"""
import subprocess
from differential import compare

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
marks = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>'
cases = [(text, keys)
         for text in ['aªbºcµd', 'foo ª bar º baz µqux', 'ªºµ']
         for keys in ['w', 'ww', 'www', 'wwww', 'e', 'ee', '$b', '$bb',
                      'dw', 'd2w', 'cwX\x1b', 'yw', 'diw', 'daw', 'lciwX\x1b', 'vwd']]
for text, keys in cases:
    compare(text, keys, observed_registers='.:/%#', observed_marks=marks)
print(f'keyword motions: {len(cases)} complete movement/edit/object/Visual states matched Native Vim 8.2')
