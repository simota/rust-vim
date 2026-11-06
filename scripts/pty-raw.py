#!/usr/bin/env python3
"""記録した特殊キーとリテラルUnicodeの本文貼付・描画・保存を検証する。"""
from pathlib import Path
import runpy
run=runpy.run_path(str(Path(__file__).with_name('pty-macro.py')))['run']
for keys, expected, before, after in [
    ('qaix\x7fY\x1bq"ap', b'Yix\x80kbY\x1babcdef\n',(1,2),(1,1)),
    ('qai\u0080kb\x1bq"ap','\u0080kbi\u0080kb\x1babcdef\n'.encode(),(1,7),(1,6)),
]:
    def token(pos): return f'\x1b[{pos[0]};{pos[1]}H\x1b[?25h'.encode()
    run(keys,expected,token(before),token(after))
print('pty raw: recorded raw bytes and literal Unicode rendered and saved distinctly; terminal restored')
