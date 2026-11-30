#!/usr/bin/env python3
"""pty入力を意図した個別キーとしてVimへ配送する回帰。"""
from pathlib import Path
import errno
import json
import os
import pty
import select
import tempfile
import time
import unittest
from unittest.mock import Mock, patch
from differential import vim_quote, vim_state


class NativeResourceCleanup(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name)
        self.descriptors = []
        openpty = pty.openpty

        def record_openpty():
            pair = openpty()
            self.descriptors.extend(pair)
            for descriptor in pair:
                self.addCleanup(self.close_if_open, descriptor)
            return pair

        self.enterContext(patch('differential.pty.openpty', side_effect=record_openpty))

    @staticmethod
    def close_if_open(descriptor):
        try:
            os.close(descriptor)
        except OSError as error:
            if error.errno != errno.EBADF:
                raise

    def assert_descriptors_closed(self):
        self.assertEqual(len(self.descriptors), 2)
        for descriptor in self.descriptors:
            with self.subTest(descriptor=descriptor):
                with self.assertRaises(OSError) as error:
                    os.fstat(descriptor)
                self.assertEqual(error.exception.errno, errno.EBADF)

    def test_spawn_failure_closes_both_pty_descriptors(self):
        failure = FileNotFoundError(errno.ENOENT, 'reference executable missing', 'vim')
        with patch('differential.subprocess.Popen', side_effect=failure):
            with self.assertRaises(FileNotFoundError) as error:
                vim_state('abc', '', self.directory)
        self.assertIs(error.exception, failure)
        self.assert_descriptors_closed()

    def test_terminal_setup_failure_closes_both_pty_descriptors(self):
        failure = OSError(errno.EIO, 'injected terminal setup failure')
        with patch('differential.fcntl.ioctl', side_effect=failure):
            with patch('differential.subprocess.Popen') as spawn:
                with self.assertRaises(OSError) as error:
                    vim_state('abc', '', self.directory)
        self.assertIs(error.exception, failure)
        spawn.assert_not_called()
        self.assert_descriptors_closed()

    def test_observation_failure_reaps_child_and_closes_both_pty_descriptors(self):
        failure = OSError(errno.EIO, 'injected observation failure')
        process = Mock()
        process.poll.return_value = None
        with patch('differential.subprocess.Popen', return_value=process):
            with patch('differential.select.select', side_effect=failure):
                with self.assertRaises(OSError) as error:
                    vim_state('abc', '', self.directory)
        self.assertIs(error.exception, failure)
        process.kill.assert_called_once_with()
        process.wait.assert_called_once_with()
        self.assert_descriptors_closed()

    def test_child_cleanup_failure_still_closes_both_pty_descriptors(self):
        for operation in ['kill', 'wait']:
            with self.subTest(operation=operation):
                self.descriptors.clear()
                observation_failure = RuntimeError('injected observation failure')
                cleanup_failure = OSError(errno.EIO, 'injected child cleanup failure')
                process = Mock()
                process.poll.return_value = None
                getattr(process, operation).side_effect = cleanup_failure
                with patch('differential.subprocess.Popen', return_value=process):
                    with patch('differential.select.select', side_effect=observation_failure):
                        with self.assertRaises(OSError) as error:
                            vim_state('abc', '', self.directory)
                self.assertIs(error.exception, cleanup_failure)
                process.kill.assert_called_once_with()
                if operation == 'kill':
                    process.wait.assert_not_called()
                else:
                    process.wait.assert_called_once_with()
                self.assert_descriptors_closed()

    def test_success_closes_both_pty_descriptors_without_killing_exited_child(self):
        (self.directory / 'ready').write_text('ready\n')
        (self.directory / 'state.json').write_text(json.dumps({
            'raw_lines': ['abc'], 'cursor': [1, 1], 'registers': {}, 'marks': {},
        }) + '\n')
        process = Mock(returncode=0)
        process.poll.return_value = 0
        with patch('differential.subprocess.Popen', return_value=process):
            with patch('differential.os.write', side_effect=lambda _fd, data: len(data)):
                state = vim_state('abc', '', self.directory)
        self.assertEqual(state, {'text': 'abc', 'cursor': [1, 1], 'registers': {}, 'marks': {}})
        process.wait.assert_called_once_with(timeout=5)
        process.kill.assert_not_called()
        self.assert_descriptors_closed()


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
