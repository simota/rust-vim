#!/usr/bin/env python3
"""M0: 実端末経路での描画、キー入力、終了と端末設定の復元。"""
import fcntl
import json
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
transcript = bytearray()


def wait_for(predicate, expected):
    deadline = time.monotonic() + 5
    while not predicate():
        assert time.monotonic() < deadline, (expected, data)
        if select.select([master], [], [], 0.1)[0]:
            chunk = os.read(master, 65536)
            data.extend(chunk)
            transcript.extend(chunk)


def receive_until(token):
    wait_for(lambda: token in data, token)


def footer():
    screen = json.loads(subprocess.check_output(
        ['target/debug/examples/command-screen', '--full'],
        input=bytes(transcript), timeout=5))
    return ''.join(screen['grid'][-1]).rstrip()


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
    refusal = 'E37: No write since last change (add ! to override)'
    wait_for(lambda: footer() == refusal, refusal)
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
