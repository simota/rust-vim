#!/usr/bin/env python3
"""Each project invariant passes on the checkout and fails on a violating copy."""
import importlib.util
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location(
    'invariants', Path(__file__).with_name('check-project-invariants.py'))
invariants = importlib.util.module_from_spec(spec)
spec.loader.exec_module(invariants)
COPIED = ['Cargo.lock', 'Dockerfile', '.github', 'scripts', 'crates/rust-vim/tests/recovery.rs',
          'crates/rv-engine/src/cells/ambiguous.rs', 'crates/rv-regex/src/casefold_data.rs',
          'crates/rv-regex/src/posix.rs', 'crates/rv-engine/src/substitute/case_data.rs',
          'vendor/fancy-regex']


class Invariants(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        tracked = subprocess.check_output(['git', 'ls-files', '--cached', '--others', '--exclude-standard', '--', *COPIED], cwd=ROOT, text=True)
        for relative in tracked.split():
            target = self.root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / relative, target)

    def tearDown(self):
        self.temp.cleanup()

    def errors(self):
        return invariants.check(self.root, dependencies=False)

    def edit(self, relative, old, new):
        path = self.root / relative
        text = path.read_text()
        self.assertIn(old, text)
        path.write_text(text.replace(old, new, 1))

    def test_checkout_passes(self):
        self.assertEqual(invariants.check(ROOT), [])
        self.assertEqual(self.errors(), [])

    def test_vendored_source_edit_fails(self):
        self.edit('vendor/fancy-regex/src/lib.rs', 'fn ', 'fn  ')
        self.assertIn('src/lib.rs: differs from the pinned upstream file', '\n'.join(self.errors()))

    def test_vendored_patch_edit_fails(self):
        self.edit('vendor/fancy-regex/src/compile.rs', 'pool_capacity(1)', 'pool_capacity(2)')
        self.assertIn('src/compile.rs: differs from the recorded rust-vim patch', '\n'.join(self.errors()))

    def test_vendored_corpus_edit_and_extra_file_fail(self):
        (self.root / 'vendor/fancy-regex/tests/oniguruma/test_utf8.c').write_text('')
        (self.root / 'vendor/fancy-regex/src/extra.rs').write_text('')
        errors = '\n'.join(self.errors())
        self.assertIn('tests/oniguruma/test_utf8.c: differs', errors)
        self.assertIn('src/extra.rs: file not in the pinned upstream crate', errors)

    def test_vendored_agent_guide_may_be_absent_but_not_edited(self):
        path = self.root / 'vendor/fancy-regex/AGENTS.md'
        path.unlink()
        self.assertEqual(self.errors(), [])
        path.write_text('changed')
        self.assertIn('AGENTS.md: differs', '\n'.join(self.errors()))

    def test_old_regex_automata_fails(self):
        self.edit('Cargo.lock', 'name = "regex-automata"\nversion = "0.4.18"',
                  'name = "regex-automata"\nversion = "0.4.17"')
        self.assertIn('regex-automata 0.4.17 < 0.4.18', '\n'.join(self.errors()))

    def test_disagreeing_pins_fail(self):
        self.edit('Dockerfile', 'FROM rust:1.92.0-', 'FROM rust:1.93.0-')
        self.edit('scripts/fuzz.py', "toolchain = 'nightly-", "toolchain = 'nightly-x")
        self.edit('Dockerfile', 'v8.2.3995.tar', 'v8.2.4000.tar')
        errors = '\n'.join(self.errors())
        self.assertIn('stable pins disagree', errors)
        self.assertIn('nightly pins disagree', errors)
        self.assertIn('vim-patch pins disagree', errors)

    def test_unregistered_script_fails(self):
        (self.root / 'scripts/pty-new-check.py').write_text('')
        self.assertIn('scripts/pty-new-check.py: not in scripts/ci-tests.json and not registered',
                      '\n'.join(self.errors()))

    def test_registry_entries_must_be_backed(self):
        path = self.root / 'scripts/ci-unlisted.json'
        registry = json.loads(path.read_text())
        entries = registry['scripts']
        entries['scripts/pty-recover.py']['runner'] = 'scripts/ci.sh'
        entries['scripts/pty-filter-footer.py']['reason'] = ' '
        entries['scripts/gone.py'] = {'role': 'hand-run', 'reason': 'x'}
        entries['scripts/differential.py'] = {'role': 'hand-run', 'reason': 'x'}
        entries['scripts/bulk-ops.py']['role'] = 'sometimes'
        path.write_text(json.dumps(registry))
        errors = '\n'.join(self.errors())
        self.assertIn('scripts/ci.sh does not reference scripts/pty-recover.py', errors)
        self.assertIn('pty-filter-footer.py (unscheduled) needs a reason', errors)
        self.assertIn('scripts/gone.py does not exist', errors)
        self.assertIn('scripts/differential.py is also in scripts/ci-tests.json', errors)
        self.assertIn("unknown role 'sometimes'", errors)


if __name__ == '__main__':
    unittest.main()
