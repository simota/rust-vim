#!/usr/bin/env python3
"""Visualの選択・編集・反復と保存、端末復元を検証する。"""
from pathlib import Path
import runpy
run=runpy.run_path(str(Path(__file__).with_name('pty-macro.py')))['run']
def token(pos):
    return pos if isinstance(pos, bytes) else f'\x1b[{pos[0]};{pos[1]}H\x1b[?25h'.encode()
for keys,expected,before,after in [
    ('vld',b'cdef\n',(1,1),(1,1)),
    ('vld.',b'ef\n',(1,1),(1,1)),
    ('vlcX\x1b',b'Xcdef\n',(1,2),(1,1)),
    ('VcX\x1b',b'X\n',(1,2),(1,1)),
    # Escape keeps the cursor in place, so wait for dehighlighting instead of its position.
    ('vl\x1b',b'abcdef\n',(1,2),b'\x1b[1;1H\x1b[0ma'),
    ('v$y',b'abcdef\n',(1,1),(1,1)),
]: run(keys,expected,token(before),token(after))
print('pty visual: 6 select/delete/change/line/repeat/Escape/yank cases saved; terminal restored')
