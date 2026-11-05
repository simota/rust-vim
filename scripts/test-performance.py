#!/usr/bin/env python3
"""性能ゲートの集計と測定ファイルの内容を検証する。"""
import importlib.util
from pathlib import Path
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('performance', Path(__file__).with_name('performance.py'))
performance = importlib.util.module_from_spec(spec)
spec.loader.exec_module(performance)


class PerformanceContract(unittest.TestCase):
    def test_quantile_uses_individual_samples_and_nearest_rank(self):
        samples = list(range(1, 101))
        result = performance.summarize('input/ascii-lines/start', samples, 100)
        self.assertEqual(result['p99_ns'], 99)
        self.assertEqual(result['p50_ns'], 50)
        self.assertEqual(result['max_ns'], 100)
        self.assertEqual(result['samples_ns'], samples)
        self.assertTrue(result['passed'])

    def test_limit_is_strict_and_slow_tail_is_not_hidden_by_average(self):
        result = performance.summarize('input/ascii-lines/start', [1] * 98 + [16, 17], 16)
        self.assertEqual(result['p99_ns'], 16)
        self.assertFalse(result['passed'])
        startup = performance.summarize('startup', [1] * 99 + [30], 30)
        self.assertFalse(startup['passed'])
        with self.assertRaises(ValueError):
            performance.summarize('startup', [], 30)
        with self.assertRaises(ValueError):
            performance.summarize('startup', [-1], 30)

    def test_gate_requires_every_profile_and_at_least_100_samples(self):
        reports = [performance.summarize(name, [1] * 100, limit)
                   for name, limit in performance.METRICS.items()]
        self.assertTrue(performance.suite_passed(reports))
        self.assertFalse(performance.suite_passed(reports[:-1]))
        reports[0] = performance.summarize(reports[0]['name'], [1] * 99, reports[0]['limit_ns'])
        self.assertFalse(performance.suite_passed(reports))

    def test_fixtures_have_exact_byte_size_and_valid_utf8(self):
        with tempfile.TemporaryDirectory() as directory:
            for profile in performance.PROFILES:
                path = Path(directory) / profile
                performance.write_fixture(path, profile, 10_000)
                data = path.read_bytes()
                self.assertEqual(len(data), 10_000)
                self.assertTrue(data.startswith(b'BENCH-'))
                self.assertTrue(data.endswith(b'\n'))
                data.decode('utf-8')
                if profile == 'long-line':
                    self.assertEqual(data.count(b'\n'), 1)
                else:
                    self.assertGreater(data.count(b'\n'), 1)


if __name__ == '__main__':
    unittest.main()
