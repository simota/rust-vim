#!/usr/bin/env python3
"""PTY Exの分割が全実行条件と失敗伝播を保持することを検証する。"""
import contextlib
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import patch


SCRIPT = Path(__file__).with_name('pty-ex.py')
spec = importlib.util.spec_from_file_location('pty_ex', SCRIPT)
pty_ex = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pty_ex)


class ShardingTests(unittest.TestCase):
    def test_original_execution_arguments_are_preserved(self):
        # Snapshot of every run() argument in 5332593:scripts/pty-ex.py,
        # including both binaries, raw bytes, expected failures, and timeout cases.
        # Update this only when intentionally changing the underlying test corpus.
        cases = pty_ex.case_runs()
        encoded = json.dumps(cases, sort_keys=True, ensure_ascii=True,
                             default=lambda value: {'bytes': value.hex()},
                             separators=(',', ':')).encode()
        self.assertEqual(len(cases), 316)
        self.assertEqual(sum(case['native'] for case in cases), 158)
        self.assertEqual(hashlib.sha256(encoded).hexdigest(),
                         '92c36fe503da7da143cc4aead763d53b9b4b5600f4512f38531530180a2b863e')

    def test_shards_cover_each_execution_exactly_once(self):
        cases = pty_ex.case_runs()
        for count in (1, 3, 16, len(cases)):
            shards = [pty_ex.selected_cases(cases, index, count) for index in range(count)]
            flattened = [entry for shard in shards for entry in shard]
            self.assertEqual(sorted(flattened), list(enumerate(cases)))
            sizes = [len(shard) for shard in shards]
            self.assertLessEqual(max(sizes) - min(sizes), 1)

    def test_invalid_shards_are_rejected(self):
        cases = pty_ex.case_runs()
        for index, count in ((0, 0), (-1, 16), (16, 16), (0, 317)):
            with self.subTest(index=index, count=count), self.assertRaises(ValueError):
                pty_ex.selected_cases(cases, index, count)

    def test_list_cases_does_not_need_vim_or_built_binaries(self):
        with patch.object(pty_ex.shutil, 'which', side_effect=AssertionError('unexpected executable lookup')):
            with patch.object(sys, 'argv', [str(SCRIPT), '--list-cases',
                                          '--case-shard-index', '3', '--case-shard-count', '16']):
                output = io.StringIO()
                with contextlib.redirect_stdout(output):
                    pty_ex.main()
        self.assertEqual(json.loads(output.getvalue()), list(range(3, 316, 16)))

    def test_execution_dispatches_only_the_selected_cases(self):
        cases = pty_ex.case_runs()
        with patch.object(sys, 'argv', [str(SCRIPT), '--case-shard-index', '5', '--case-shard-count', '16']), \
                patch.object(pty_ex.shutil, 'which', return_value='/reference/vim'), \
                patch.object(subprocess, 'check_output', return_value='VIM - Vi IMproved 8.2 '), \
                patch.object(pty_ex, 'run') as run, contextlib.redirect_stdout(io.StringIO()):
            pty_ex.main()
        self.assertEqual([call.kwargs for call in run.call_args_list], cases[5::16])

    def test_execution_failure_is_not_swallowed(self):
        with patch.object(sys, 'argv', [str(SCRIPT)]), \
                patch.object(pty_ex.shutil, 'which', return_value='/reference/vim'), \
                patch.object(subprocess, 'check_output', return_value='VIM - Vi IMproved 8.2 '), \
                patch.object(pty_ex, 'run', side_effect=AssertionError('saved byte mismatch')) as run:
            with self.assertRaisesRegex(AssertionError, 'saved byte mismatch'):
                pty_ex.main()
        self.assertEqual(run.call_count, 1)


if __name__ == '__main__':
    unittest.main()
