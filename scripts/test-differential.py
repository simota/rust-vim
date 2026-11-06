#!/usr/bin/env python3
"""pty入力を意図した個別キーとしてVimへ配送する回帰。"""
from pathlib import Path
import tempfile
import unittest
from differential import vim_state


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


if __name__ == '__main__':
    unittest.main()
