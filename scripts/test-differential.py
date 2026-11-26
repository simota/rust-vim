#!/usr/bin/env python3
"""pty入力を意図した個別キーとしてVimへ配送する回帰。"""
from pathlib import Path
import os
import select
import tempfile
import time
import unittest
from unittest.mock import patch
from differential import vim_quote, vim_state


class NativeKeyDelivery(unittest.TestCase):
    def test_escape_followed_by_open_line_and_q_is_not_ss3_f2(self):
        with tempfile.TemporaryDirectory() as directory:
            state = vim_state('abc', '\x1bOQ\x1b', Path(directory))
        self.assertEqual(state['text'], 'Q\nabc')
        self.assertEqual(state['cursor'], [1, 1])

    def test_an_escape_timeout_does_not_add_a_nop_to_recorded_keys(self):
        with tempfile.TemporaryDirectory() as directory:
            state = vim_state('abc', 'qaiX\x7fY\x1bq\x1b', Path(directory))
        self.assertEqual(state['registers']['a'], ['iX\x80kbY\x1b', 'v'])

    def test_a_repeated_observation_preserves_the_first_command_register(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            completed = root / 'repeated-observation-completed'
            write = os.write

            def duplicate_observation(descriptor, data):
                if b'let g:state=' not in data or completed.exists():
                    return write(descriptor, data)
                marker = f':call writefile(["done"], {vim_quote(completed)})\r'.encode()
                write(descriptor, data + data + marker)
                deadline = time.monotonic() + 5
                while not completed.exists():
                    self.assertLess(time.monotonic(), deadline)
                    if select.select([descriptor], [], [], .01)[0]:
                        os.read(descriptor, 65536)
                return len(data)

            with patch('differential.os.write', duplicate_observation):
                state = vim_state('xx\nxx', ':%s/x/ZZ/gc\r\x03\x1b', root,
                                  observed_registers=':')
        self.assertEqual(state['registers'][':'], ['%s/x/ZZ/gc', 'v'])


if __name__ == '__main__':
    unittest.main()
