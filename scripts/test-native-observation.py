#!/usr/bin/env python3
"""観測失敗後もNativeの終了状態と一時fixtureを保持する回帰。"""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from native_observation import read_native_json, run_with_idle_stdin


class NativeObservationEvidence(unittest.TestCase):
    def test_idle_standard_input_does_not_signal_end_of_file(self):
        check_input = "import select, sys\nsys.exit(bool(select.select([0], [], [], 0)[0]))"
        process = run_with_idle_stdin(
            [sys.executable, "-c", check_input], capture_output=True, timeout=5)
        self.assertEqual(process.returncode, 0, process.stderr)

    def failed_observation(self, state_bytes, exception):
        with tempfile.TemporaryDirectory() as directory:
            evidence = Path(directory) / 'evidence'
            evidence.mkdir()
            process = subprocess.CompletedProcess(
                ['synthetic-native', '-i', 'NONE'], -11,
                stdout=b'OUT\x00\xff\n', stderr=b'ERR\xfe\n')
            context = {'synthetic': True, 'index': 76, 'mode': 'read'}
            with tempfile.TemporaryDirectory() as fixture:
                root = Path(fixture)
                state = root / 'state'
                if state_bytes is not None:
                    state.write_bytes(state_bytes)
                (root / 'body').write_bytes(b'one\ntwo\n')
                (root / 'probe.vim').write_bytes(b'qa!\n')
                (root / 'capture-sh').write_bytes(b'#!/bin/sh\nexit 1\n')
                (root / 'capture-sh').chmod(0o700)
                with self.assertRaises(exception):
                    read_native_json(state, process, context, evidence_parent=evidence)
            artifacts = list(evidence.iterdir())
            self.assertEqual(len(artifacts), 1)
            saved = artifacts[0]
            metadata = json.loads((saved / 'process.json').read_text())
            self.assertEqual(metadata['context'], context)
            self.assertEqual(metadata['argv'], process.args)
            self.assertEqual(metadata['returncode'], -11)
            self.assertEqual(bytes(metadata['stdout']), process.stdout)
            self.assertEqual(bytes(metadata['stderr']), process.stderr)
            self.assertEqual((saved / 'fixture/body').read_bytes(), b'one\ntwo\n')
            self.assertEqual((saved / 'fixture/probe.vim').read_bytes(), b'qa!\n')
            self.assertEqual((saved / 'fixture/capture-sh').stat().st_mode & 0o777, 0o700)
            if state_bytes is None:
                self.assertFalse((saved / 'fixture/state').exists())
            else:
                self.assertEqual((saved / 'fixture/state').read_bytes(), state_bytes)

    def test_missing_state_preserves_evidence_after_fixture_cleanup_and_still_fails(self):
        self.failed_observation(None, FileNotFoundError)

    def test_invalid_state_preserves_original_bytes_and_still_fails(self):
        self.failed_observation(b'{broken\n', json.JSONDecodeError)

    def test_valid_state_keeps_nonzero_exit_policy_without_failure_artifacts(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            evidence = root / 'evidence'
            evidence.mkdir()
            state = root / 'state'
            state.write_text('{"error":"expected shell error","status":1}')
            process = subprocess.CompletedProcess(['synthetic-native'], 1, b'', b'error')
            result = read_native_json(state, process, {'synthetic': True},
                                      evidence_parent=evidence)
            self.assertEqual(result, {'error': 'expected shell error', 'status': 1})
            self.assertEqual(list(evidence.iterdir()), [])


if __name__ == '__main__':
    unittest.main()
