#!/usr/bin/env python3
"""同期検索のプロンプト・移動・編集・保存と端末復元を実端末経路で検証する。"""
from pathlib import Path
import runpy

run=runpy.run_path(str(Path(__file__).with_name('pty-macro.py')))['run']
def cursor(row,col):
    return f'\x1b[{row};{col}H\x1b[?25h'.encode()
cases=[
    ('/de\riX\x1b',b'abcXdef\n',cursor(1,5),cursor(1,4)),
    ('?de\riY\x1b',b'abcYdef\n',cursor(1,5),cursor(1,4)),
    ('/[bd]\rniN\x1b',b'abcNdef\n',cursor(1,5),cursor(1,4)),
    ('/[bd]\rNiR\x1b',b'abcRdef\n',cursor(1,5),cursor(1,4)),
    ('2/[bd]\riT\x1b',b'abcTdef\n',cursor(1,5),cursor(1,4)),
    ('d/de\r',b'def\n',b'',b''),
    ('v/de\rd',b'ef\n',b'',b''),
    ('c/de\rX\x1b.',b'Xdef\n',cursor(1,2),cursor(1,1)),
    ('/foo\x1bx',b'bcdef\n',cursor(24,5),cursor(1,1)),
    ('/\x7fx',b'bcdef\n',b'',b''),
    ('/bc/;/de\riQ\x1b',b'abcQdef\n',cursor(1,5),cursor(1,4)),
]
for args in cases:
    run(*args)
print(f'pty search: {len(cases)} prompt/direction/count/repeat/operator/Visual/cancel/chain cases saved; terminal restored')
