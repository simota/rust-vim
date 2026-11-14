#!/usr/bin/env python3
"""PTY出力のbackpressure・終了期限・非0終了を実プロセスで検証する。"""
import os
import pty
import subprocess
import sys
import unittest

from pty_wait import wait_for_exit


class ExitTests(unittest.TestCase):
    def run_child(self, program, timeout):
        master, slave = pty.openpty()
        process = subprocess.Popen([sys.executable, '-c', program],
                                   stdin=subprocess.DEVNULL, stdout=slave, stderr=slave)
        os.close(slave)
        output = bytearray()
        try:
            try:
                result = wait_for_exit(process, master, output, timeout)
            except subprocess.TimeoutExpired:
                self.assertIsNone(process.poll())
                raise
            self.assertIsNotNone(process.poll())
            self.assertEqual(process.returncode, result)
            return result, output
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)

    def test_output_backpressure_does_not_block_exit(self):
        result, output = self.run_child(
            "import sys; sys.stdout.buffer.write(b'x' * (1024 * 1024)); sys.stdout.flush()", 2)
        self.assertEqual(result, 0)
        self.assertGreater(len(output), 65536)
        self.assertEqual(set(output), {ord('x')})

    def test_no_output_child_keeps_the_deadline(self):
        with self.assertRaises(subprocess.TimeoutExpired):
            self.run_child('import time; time.sleep(60)', .05)

    def test_nonzero_exit_is_preserved(self):
        result, _ = self.run_child('raise SystemExit(7)', 2)
        self.assertEqual(result, 7)


if __name__ == '__main__':
    unittest.main()
