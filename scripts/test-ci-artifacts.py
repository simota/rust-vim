#!/usr/bin/env python3
"""Check that CI runtime archives are complete, minimal, executable and verifiable."""

import importlib.util
import io
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import tarfile
import tempfile
import unittest
from unittest import mock


def helper():
    path = Path(__file__).with_name('ci-artifacts.py')
    spec = importlib.util.spec_from_file_location('ci_artifacts', path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class RuntimeArtifacts(unittest.TestCase):
    def setUp(self):
        self.module = helper()
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.archive = self.root / 'runtime.tar.gz'
        sources = self.root / 'crates/app/examples'
        sources.mkdir(parents=True)
        for name in ['ex-driver', 'command-screen']:
            (sources / (name + '.rs')).write_text('fn main() {}\n')
        for name in ['rust-vim', 'examples/ex-driver', 'examples/command-screen']:
            self.write('target/debug/' + name, b'#!/bin/sh\nexit 0\n', 0o751)

    def write(self, path, data=b'unused', mode=0o644):
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        target.chmod(mode)
        return target

    def static_ldd(self, args, **kwargs):
        return subprocess.CompletedProcess(args, 1, '', 'not a dynamic executable\n')

    def pack(self):
        with mock.patch.object(self.module.subprocess, 'run', side_effect=self.static_ldd):
            return self.module.pack(self.root, self.archive)

    def rewrite_archive(self, change):
        with tarfile.open(self.archive, 'r:gz') as archive:
            entries = [(member, archive.extractfile(member).read()) for member in archive]
        entries = change(entries)
        with tarfile.open(self.archive, 'w:gz') as archive:
            for member, data in entries:
                member.size = len(data)
                archive.addfile(member, io.BytesIO(data))

    def test_packages_only_runtime_files_and_preserves_executable_permissions(self):
        library = self.write('target/debug/deps/libruntime.so', b'runtime library', 0o755)
        self.write('target/debug/deps/libunused_proc_macro.so')
        self.write('target/debug/deps/test-0123456789abcdef', mode=0o755)
        self.write('target/debug/examples/ex-driver-0123456789abcdef', mode=0o755)
        self.write('target/debug/examples/ex-driver.d')
        self.write('target/debug/incremental/unused.o')
        self.write('target/debug/deps/libunused.rlib')

        def ldd(args, **kwargs):
            return subprocess.CompletedProcess(args, 0,
                'linux-vdso.so.1 (0x0000)\n'
                f'libruntime.so => {library} (0x0001)\n'
                'libc.so.6 => /lib/x86_64-linux-gnu/libc.so.6 (0x0002)\n'
                '/lib64/ld-linux-x86-64.so.2 (0x0003)\n', '')

        with mock.patch.object(self.module.subprocess, 'run', side_effect=ldd):
            result = self.module.pack(self.root, self.archive)
        self.assertEqual(result['binaries'], 3)
        self.assertEqual(result['libraries'], 1)
        self.assertTrue(self.module.verify(self.root, self.archive)['verified'])
        with tarfile.open(self.archive, 'r:gz') as archive:
            expected = {str(path) for path in self.module.required_binaries(self.root)}
            expected |= {'target/debug/deps/libruntime.so', self.module.MANIFEST}
            self.assertEqual(set(archive.getnames()), expected)
            self.assertTrue(all(member.isfile() for member in archive))
            self.assertEqual(stat.S_IMODE(self.archive.stat().st_mode), 0o644)
            restored = self.root / 'restored'
            # This fixture was created and verified above; all members are regular
            # files at checked relative paths. Python 3.11.2 (bookworm) has no
            # extractall(filter=...) parameter. Production verification still
            # rejects links, absolute paths, traversal and duplicate members.
            archive.extractall(restored)
        executable = restored / 'target/debug/rust-vim'
        self.assertEqual(stat.S_IMODE(executable.stat().st_mode), 0o751)
        self.assertEqual(subprocess.run([str(executable)], check=False).returncode, 0)

    def test_missing_required_driver_fails_before_writing_archive(self):
        (self.root / 'target/debug/examples/command-screen').unlink()
        with self.assertRaisesRegex(ValueError, 'missing.*command-screen'):
            self.pack()
        self.assertFalse(self.archive.exists())

    def test_non_executable_binary_is_rejected(self):
        (self.root / 'target/debug/rust-vim').chmod(0o644)
        with self.assertRaisesRegex(ValueError, 'not executable'):
            self.pack()

    def test_symlink_and_directory_binaries_are_rejected(self):
        target = self.root / 'target/debug/rust-vim'
        target.unlink()
        target.symlink_to(self.root / 'target/debug/examples/ex-driver')
        with self.assertRaisesRegex(ValueError, 'regular file'):
            self.pack()
        target.unlink()
        target.mkdir()
        with self.assertRaisesRegex(ValueError, 'regular file'):
            self.pack()

    def test_symlinked_parent_is_rejected(self):
        examples = self.root / 'target/debug/examples'
        moved = self.root / 'outside-examples'
        examples.rename(moved)
        examples.symlink_to(moved, target_is_directory=True)
        with self.assertRaisesRegex(ValueError, 'real directory'):
            self.pack()

    def test_unresolved_runtime_library_is_rejected(self):
        failure = subprocess.CompletedProcess([], 0, 'libmissing.so => not found\n', '')
        with mock.patch.object(self.module.subprocess, 'run', return_value=failure):
            with self.assertRaisesRegex(ValueError, 'unresolved runtime dependency'):
                self.module.pack(self.root, self.archive)
        self.assertFalse(self.archive.exists())

    def test_failed_dependency_inspection_is_not_ignored(self):
        failure = subprocess.CompletedProcess([], 2, '', 'injected failure')
        with mock.patch.object(self.module.subprocess, 'run', return_value=failure):
            with self.assertRaisesRegex(ValueError, 'cannot inspect'):
                self.module.pack(self.root, self.archive)

    def test_symlinked_runtime_library_is_rejected(self):
        real = self.write('target/debug/deps/libactual.so')
        link = real.with_name('liblink.so')
        link.symlink_to(real)
        result = subprocess.CompletedProcess([], 0, f'liblink.so => {link} (0x0001)\n', '')
        with mock.patch.object(self.module.subprocess, 'run', return_value=result):
            with self.assertRaisesRegex(ValueError, 'regular file'):
                self.module.pack(self.root, self.archive)

    def test_checksum_and_permissions_are_verified(self):
        self.pack()

        def corrupt(entries):
            member, data = entries[0]
            entries[0] = member, bytes([data[0] ^ 1]) + data[1:]
            return entries

        self.rewrite_archive(corrupt)
        with self.assertRaisesRegex(ValueError, 'checksum'):
            self.module.verify(self.root, self.archive)
        self.pack()

        def chmod(entries):
            entries[0][0].mode = 0o644
            return entries

        self.rewrite_archive(chmod)
        with self.assertRaisesRegex(ValueError, 'permissions'):
            self.module.verify(self.root, self.archive)

    def test_required_driver_cannot_be_omitted_from_archive_and_manifest(self):
        self.pack()
        missing = 'target/debug/examples/command-screen'

        def omit(entries):
            result = []
            for member, data in entries:
                if member.name == missing:
                    continue
                if member.name == self.module.MANIFEST:
                    manifest = json.loads(data)
                    manifest['files'] = [item for item in manifest['files'] if item['path'] != missing]
                    data = json.dumps(manifest).encode()
                result.append((member, data))
            return result

        self.rewrite_archive(omit)
        with self.assertRaisesRegex(ValueError, 'required binary is missing'):
            self.module.verify(self.root, self.archive)

    def test_duplicate_or_unsafe_archive_entries_are_rejected(self):
        for name in ['target/debug/rust-vim', '../outside', '/absolute']:
            with self.subTest(name=name):
                self.pack()

                def append(entries):
                    member = tarfile.TarInfo(name)
                    entries.append((member, b'unexpected'))
                    return entries

                self.rewrite_archive(append)
                with self.assertRaisesRegex(ValueError, 'duplicate|unsafe'):
                    self.module.verify(self.root, self.archive)

    def test_pack_failure_does_not_publish_partial_archive(self):
        with mock.patch.object(self.module.subprocess, 'run', side_effect=self.static_ldd):
            with mock.patch.object(self.module.HashingReader, 'read', side_effect=OSError('injected read failure')):
                with self.assertRaises(OSError):
                    self.module.pack(self.root, self.archive)
        self.assertFalse(self.archive.exists())
        self.assertEqual(list(self.root.glob('.ci-runtime-*')), [])

    def test_repository_script_binary_references_are_all_packaged(self):
        root = Path(__file__).resolve().parent.parent
        expected = {str(path) for path in self.module.required_binaries(root)}
        referenced = set()
        for script in (root / 'scripts').rglob('*.py'):
            if script.name in {'ci-artifacts.py', 'test-ci-artifacts.py'}:
                continue
            referenced.update(re.findall(r'target/debug/(?:examples/)?[A-Za-z0-9][A-Za-z0-9_.-]*', script.read_text()))
        self.assertLessEqual(referenced, expected)


if __name__ == '__main__':
    unittest.main()
