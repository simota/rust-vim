#!/usr/bin/env python3
"""縮小結果が不一致を維持し、不要な入力を残さないことを独立oracleで検証する。"""
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('minimize', Path(__file__).with_name('minimize-differential.py'))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class Minimization(unittest.TestCase):
    def test_overflow_oracle_still_fails_and_no_single_removal_still_fails(self):
        def mismatches(values):
            correct = sum(values)
            wrapped = (correct + 2**31) % 2**32 - 2**31
            return correct != wrapped
        result = module.minimize_items([0, 5, 2**31, -5, 0], mismatches)
        self.assertTrue(mismatches(result))
        for index in range(len(result)):
            self.assertFalse(mismatches(result[:index] + result[index+1:]))

    def test_empty_failure_can_reduce_to_empty(self):
        self.assertEqual(module.minimize_items(list('日本語'), lambda _: True), [])

    def test_order_and_unicode_codepoints_are_preserved(self):
        def mismatches(values):
            return '日語' in ''.join(values)
        result = module.minimize_items(list('x日語yy'), mismatches)
        self.assertEqual(''.join(result), '日語')


if __name__ == '__main__':
    unittest.main()
