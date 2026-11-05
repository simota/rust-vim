#!/usr/bin/env python3
"""M0: 実端末経路での描画、キー入力、終了と端末設定の復元。"""
import fcntl
import os
import pty
import select
import struct
import subprocess
import termios
import time

master, slave = pty.openpty()
fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
original = termios.tcgetattr(slave)
process = subprocess.Popen(['target/debug/rust-vim'], stdin=slave, stdout=slave,
                           stderr=slave, env={**os.environ, 'TERM': 'xterm-256color'})
data = bytearray()


def receive_until(token):
    deadline = time.monotonic() + 5
    while token not in data:
        assert time.monotonic() < deadline, (token, data)
        if select.select([master], [], [], 0.1)[0]:
            data.extend(os.read(master, 65536))


try:
    receive_until(b'~')
    data.clear()
    os.write(master, b'iA')
    receive_until(b'A')
    data.clear()
    os.write(master, b'\x1b')
    receive_until(b'\x1b[1;1H')
    data.clear()
    os.write(master, b'x')
    receive_until(b'\x1b[1;1H\x1b[0m ')
    data.clear()
    os.write(master, b':x')
    receive_until(b'x')
    os.write(master, b'\x7fq\r')
    receive_until('未'.encode())
    assert process.poll() is None, '未保存変更で終了した'
    os.write(master, b':q!\r')
    assert process.wait(timeout=5) == 0
    receive_until(b'\x1b[?1049l')
    assert termios.tcgetattr(slave) == original, '端末属性が復元されていない'
    print('pty smoke: Insert/x redraw, command redraw, :q refusal/:q! exit, terminal restoration passed')
finally:
    if process.poll() is None:
        process.kill()
        process.wait()
    os.close(master)
    os.close(slave)
