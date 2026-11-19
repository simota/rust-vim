#!/usr/bin/env python3
"""実際のPTY待機関数に終了競合・期限切れ・予期しない終了を注入する。"""
import ast
from pathlib import Path
from types import SimpleNamespace
import unittest


def wait_functions():
    for path in sorted(Path(__file__).parent.glob('pty-*.py')):
        for node in ast.walk(ast.parse(path.read_text())):
            if not isinstance(node, ast.FunctionDef) or node.name != 'wait':
                continue
            if len(node.args.args) != 1:
                continue
            argument = node.args.args[0].arg
            if any(isinstance(call, ast.Call) and isinstance(call.func, ast.Name)
                   and call.func.id == argument for call in ast.walk(node)):
                yield f'{path.name}:{node.lineno}', node


class Process:
    def __init__(self, statuses):
        self.statuses = iter(statuses)
        self.returncode = None

    def poll(self):
        self.returncode = next(self.statuses, self.returncode)
        return self.returncode


def make_wait(node, process, pump, ticks=(0,)):
    times = iter(ticks)
    last = 0

    def monotonic():
        nonlocal last
        last = next(times, last)
        return last

    def pump_once(timeout=0.02):
        pump(timeout)

    def select(readers, writers, errors, timeout):
        pump(timeout)
        return [], [], []

    namespace = dict(proc=process, process=process, child=process, pump=pump_once,
                     binary='test', grid=lambda: [],
                     receive=lambda: pump(0.02), index=0, label='test', name='test',
                     time=SimpleNamespace(monotonic=monotonic), result={},
                     raw=bytearray(), trace=bytearray(), case={}, side='test', kind='',
                     native=False, unit='', command='', token='', mode='',
                     select=SimpleNamespace(select=select), master=0,
                     screen=lambda: {'rows': ['test'], 'cursor': [0, 0]})
    module = ast.Module(body=[node], type_ignores=[])
    exec(compile(module, '<actual PTY wait>', 'exec'), namespace)
    return namespace['wait']


class WaitTests(unittest.TestCase):
    def setUp(self):
        self.functions = list(wait_functions())
        self.assertGreaterEqual(len(self.functions), 26)

    def test_exit_between_predicate_and_liveness_poll(self):
        for name, node in self.functions:
            for status in [0, 7]:
                with self.subTest(wait=name, status=status):
                    process = Process([None, status])
                    wait = make_wait(node, process, lambda _: None)
                    wait(lambda: process.poll() is not None)

    def test_unexpected_exit_still_fails(self):
        for name, node in self.functions:
            for status in [0, 7]:
                with self.subTest(wait=name, status=status):
                    wait = make_wait(node, Process([status]), lambda _: None)
                    with self.assertRaises(AssertionError):
                        wait(lambda: False)

    def test_deadline_still_fails(self):
        for name, node in self.functions:
            with self.subTest(wait=name):
                wait = make_wait(node, Process([None]), lambda _: None, [0, 11])
                with self.assertRaises(AssertionError):
                    wait(lambda: False)

    def test_live_process_pumps_until_ready(self):
        for name, node in self.functions:
            with self.subTest(wait=name):
                pumped = []
                wait = make_wait(node, Process([None]), pumped.append)
                wait(lambda: bool(pumped))
                self.assertEqual(pumped, [0.02])

    def test_ready_predicate_needs_no_process_check(self):
        for name, node in self.functions:
            with self.subTest(wait=name):
                class UnusedProcess:
                    def poll(self):
                        raise AssertionError('ready predicate must return immediately')
                wait = make_wait(node, UnusedProcess(), lambda _: None)
                wait(lambda: True)


if __name__ == '__main__':
    unittest.main()
