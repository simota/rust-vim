#!/usr/bin/env python3
"""協調再生のCtrl-C中断、undo、保存と端末復元を検証する。"""
from pathlib import Path
import runpy

run = runpy.run_path(str(Path(__file__).with_name('pty-macro.py')))['run']
for keys, expected, before_escape, after_escape in [
    ('qa@aq@a\x03iQ\x1b', b'Qabcdef\n', (1, 2), (1, 1)),
    ('qaxq1000000000@a\x03iQ\x1b', b'Qbcdef\n', (1, 2), (1, 1)),
    ('qaiX\x1b@aq@a\x03uiQ\x1b', b'QXabcdef\n', (1, 2), (1, 1)),
    ('qaiXY\x03q@a', b'XXYYabcdef\n', (1, 1), (1, 1)),
    ('qa:foo\x03q@aiQ\x1b', b'Qabcdef\n', (1, 2), (1, 1)),
]:
    def token(pos):
        return f'\x1b[{pos[0]};{pos[1]}H\x1b[?25h'.encode()
    run(keys, expected, token(before_escape), token(after_escape), wait_after_interrupt=True)
print('pty interrupt: 5 recursive/counted/editing replay, undo and recorded Ctrl-C cases saved; terminal restored')
