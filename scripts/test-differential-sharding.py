#!/usr/bin/env python3
"""差分テスト分割の全件被覆、固定コーパス、失敗case IDを検証する。"""
import contextlib
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

import differential


SCRIPT = Path(__file__).with_name('differential-generated-m2.py')
spec = importlib.util.spec_from_file_location('generated_m2', SCRIPT)
generated = importlib.util.module_from_spec(spec)
spec.loader.exec_module(generated)


class MainDifferentialShardingTests(unittest.TestCase):
    def test_original_compare_arguments_are_preserved(self):
        # Every main compare() call from 5332593:scripts/differential.py,
        # including marks, registers, file history, and documented differences.
        cases = differential.case_runs()
        encoded = json.dumps(cases, sort_keys=True, ensure_ascii=True,
                             separators=(',', ':')).encode()
        self.assertEqual(len(cases), 4120)
        self.assertEqual(hashlib.sha256(encoded).hexdigest(),
                         'b3229f7edda5594e532651ed190c2eac3297f95e19de0d0457227d59ddca022c')

    def test_shards_cover_original_calls_exactly_once(self):
        cases = differential.case_runs()
        for count in (1, 3, 32):
            shards = [differential.selected_cases(cases, index, count) for index in range(count)]
            self.assertEqual(sorted(item for shard in shards for item in shard), list(enumerate(cases)))
            self.assertLessEqual(max(map(len, shards)) - min(map(len, shards)), 1)

    def test_invalid_shards_are_rejected(self):
        cases = differential.case_runs()
        for index, count in ((0, 0), (-1, 32), (32, 32), (0, 4121)):
            with self.subTest(index=index, count=count), self.assertRaises(ValueError):
                differential.selected_cases(cases, index, count)

    def test_list_cases_needs_no_external_binaries(self):
        with patch.object(sys, 'argv', ['differential.py', '--list-cases', '--case-shard-index', '7',
                                      '--case-shard-count', '32']), \
                patch.object(differential.subprocess, 'check_output', side_effect=AssertionError('unexpected process')):
            output = io.StringIO()
            with contextlib.redirect_stdout(output):
                differential.main()
        self.assertEqual(json.loads(output.getvalue()), list(range(7, 4120, 32)))

    def test_main_dispatches_selected_original_arguments(self):
        with patch.object(sys, 'argv', ['differential.py', '--case-shard-index', '7', '--case-shard-count', '32']), \
                patch.object(differential.subprocess, 'check_output', return_value='VIM - Vi IMproved 8.2 '), \
                patch.object(differential, 'compare') as compare, contextlib.redirect_stdout(io.StringIO()):
            differential.main()
        self.assertEqual([(call.args, call.kwargs) for call in compare.call_args_list],
                         differential.case_runs()[7::32])

    def test_comparison_failure_is_propagated(self):
        with patch.object(sys, 'argv', ['differential.py']), \
                patch.object(differential.subprocess, 'check_output', return_value='VIM - Vi IMproved 8.2 '), \
                patch.object(differential, 'compare', side_effect=AssertionError('register mismatch')) as compare:
            with self.assertRaisesRegex(AssertionError, 'register mismatch'):
                differential.main()
        self.assertEqual(compare.call_count, 1)


class GeneratedDifferentialShardingTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.fixtures = generated.cases()

    def test_original_seed_corpus_and_atoms_are_preserved(self):
        # This is the full pre-sharding corpus digest emitted by the original script.
        self.assertEqual(generated.SEED, 0x5256494D2026)
        self.assertEqual(generated.COUNT, 10_000)
        self.assertEqual(len(self.fixtures), 10_000)
        encoded = json.dumps(self.fixtures, ensure_ascii=False, sort_keys=True).encode()
        self.assertEqual(hashlib.sha256(encoded).hexdigest(),
                         'f15834fe6c5ea0996e7d2706cd9cede6d1e0efb35ef9945e2c18725b436a06b3')
        for index, case in enumerate(self.fixtures):
            self.assertEqual(''.join(generated.CASE_ATOMS[index]) + '\x1b\x1b', case['keys'])

    def test_shards_cover_all_ten_thousand_original_cases(self):
        for count in (1, 3, 32):
            shards = [generated.selected_cases(self.fixtures, index, count) for index in range(count)]
            self.assertEqual(sorted(item for shard in shards for item in shard), list(enumerate(self.fixtures)))
            self.assertLessEqual(max(map(len, shards)) - min(map(len, shards)), 1)

    def test_invalid_shards_and_workers_are_rejected(self):
        for index, count in ((0, 0), (-1, 32), (32, 32), (0, 10001)):
            with self.subTest(index=index, count=count), self.assertRaises(ValueError):
                generated.selected_cases(self.fixtures, index, count)
        with patch.object(sys, 'argv', [str(SCRIPT), '--workers', '0']), \
                patch.object(generated, 'compare') as compare, contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(SystemExit) as failure:
                generated.main()
        self.assertEqual(failure.exception.code, 2)
        compare.assert_not_called()

    def test_list_cases_has_global_indexes_and_runs_no_comparisons(self):
        with patch.object(sys, 'argv', [str(SCRIPT), '--list-cases', '--case-shard-index', '13',
                                      '--case-shard-count', '32']), patch.object(generated, 'compare') as compare:
            output = io.StringIO()
            with contextlib.redirect_stdout(output):
                generated.main()
        self.assertEqual(json.loads(output.getvalue()), list(range(13, 10_000, 32)))
        compare.assert_not_called()

    def test_dispatch_preserves_all_observed_registers_and_marks(self):
        with patch.object(sys, 'argv', [str(SCRIPT), '--case-shard-index', '13', '--case-shard-count', '32',
                                      '--workers', '1']), \
                patch.object(generated, 'compare') as compare, contextlib.redirect_stdout(io.StringIO()):
            generated.main()
        self.assertEqual(compare.call_count, len(self.fixtures[13::32]))
        for call, case in zip(compare.call_args_list, self.fixtures[13::32]):
            self.assertEqual(call.args, (case['initial'], case['keys']))
            self.assertEqual(call.kwargs, {'initial_registers': case['initial_registers'],
                                          'observed_registers': '.:/', 'observed_marks': generated.MARKS})

    def test_failure_minimization_uses_original_global_index(self):
        error = AssertionError('state mismatch')
        with patch.object(sys, 'argv', [str(SCRIPT), '--case-shard-index', '13', '--case-shard-count', '32',
                                      '--workers', '1']), \
                patch.object(generated, 'compare', side_effect=error), \
                patch.object(generated, 'report_failure') as report, contextlib.redirect_stdout(io.StringIO()):
            with self.assertRaisesRegex(AssertionError, 'state mismatch'):
                generated.main()
        report.assert_called_once_with(13, self.fixtures[13], error)


if __name__ == '__main__':
    unittest.main()
