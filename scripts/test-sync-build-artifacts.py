#!/usr/bin/env python3
"""ビルド成果物の同期範囲と失敗時の扱いを検証する。"""
import errno
import importlib.util
import os
from pathlib import Path
import stat
import tempfile
import unittest
from unittest import mock


def helper():
    path = Path(__file__).with_name('sync-build-artifacts.py')
    spec = importlib.util.spec_from_file_location('sync_build_artifacts', path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class SyncBuildArtifacts(unittest.TestCase):
    def test_syncs_owned_inodes_once_without_following_links(self):
        module = helper()
        with tempfile.TemporaryDirectory() as directory:
            parent = Path(directory)
            root = parent / 'target'
            nested = root / 'nested'
            nested.mkdir(parents=True)
            artifact = root / 'object'
            artifact.write_bytes(b'object')
            os.link(artifact, nested / 'same-object')
            outside = parent / 'outside'
            outside.mkdir()
            sentinel = outside / 'sentinel'
            sentinel.write_bytes(b'outside')
            (root / 'file-link').symlink_to(sentinel)
            (root / 'directory-link').symlink_to(outside, target_is_directory=True)
            synced = []
            real_fsync = os.fsync

            def record(descriptor):
                info = os.fstat(descriptor)
                synced.append((info.st_dev, info.st_ino, stat.S_ISDIR(info.st_mode)))
                real_fsync(descriptor)

            with mock.patch.object(module.os, 'fsync', side_effect=record):
                result = module.sync_artifacts(root)
            expected = {(p.stat().st_dev, p.stat().st_ino, p.is_dir())
                        for p in [artifact, nested, root]}
            self.assertEqual(set(synced), expected)
            self.assertEqual(len(synced), 3)
            self.assertEqual(result['files'], 1)
            self.assertEqual(result['directories'], 2)
            self.assertEqual(result['symlinks_skipped'], 2)
            self.assertEqual(result['bytes'], len(b'object'))
            self.assertEqual(sentinel.read_bytes(), b'outside')

    def test_fsync_failure_is_reported_and_descriptor_is_closed(self):
        module = helper()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'object').write_bytes(b'object')
            descriptors = []

            def fail(descriptor):
                descriptors.append(descriptor)
                raise OSError(errno.EIO, 'injected fsync failure')

            with mock.patch.object(module.os, 'fsync', side_effect=fail):
                with self.assertRaises(OSError) as error:
                    module.sync_artifacts(root)
            self.assertEqual(error.exception.errno, errno.EIO)
            self.assertEqual(len(descriptors), 1)
            with self.assertRaises(OSError) as error:
                os.fstat(descriptors[0])
            self.assertEqual(error.exception.errno, errno.EBADF)

    def test_missing_or_symlinked_target_is_rejected(self):
        module = helper()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            actual = root / 'actual'
            actual.mkdir()
            link = root / 'target-link'
            link.symlink_to(actual, target_is_directory=True)
            for target in [root / 'missing', link]:
                with self.subTest(target=target):
                    with self.assertRaises(ValueError):
                        module.sync_artifacts(target)


if __name__ == '__main__':
    unittest.main()
