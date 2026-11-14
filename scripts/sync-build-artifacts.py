#!/usr/bin/env python3
"""コンパイル完了後、Cargo成果物の書戻しを同期してからテストを開始する。"""
import argparse
import json
import os
from pathlib import Path
import stat
import subprocess
import time


def sync_artifacts(target):
    root = Path(target)
    if root.is_symlink() or not root.is_dir():
        raise ValueError('build target must be a real directory')
    started = time.monotonic()
    files = directories = symlinks = total_bytes = 0
    seen = set()

    def fail(error):
        raise error

    for current, names, leaves in os.walk(root, topdown=False, followlinks=False, onerror=fail):
        current = Path(current)
        for name in leaves:
            path = current / name
            info = path.lstat()
            if stat.S_ISLNK(info.st_mode):
                symlinks += 1
                continue
            if not stat.S_ISREG(info.st_mode):
                raise ValueError('unexpected non-file build artifact: ' + str(path))
            key = info.st_dev, info.st_ino
            if key in seen:
                continue
            descriptor = os.open(path, os.O_RDONLY | os.O_CLOEXEC | os.O_NOFOLLOW | os.O_NONBLOCK)
            try:
                opened = os.fstat(descriptor)
                if not stat.S_ISREG(opened.st_mode) or (opened.st_dev, opened.st_ino) != key:
                    raise ValueError('build artifact changed while opening: ' + str(path))
                os.fsync(descriptor)
            finally:
                os.close(descriptor)
            seen.add(key)
            files += 1
            total_bytes += info.st_size
        symlinks += sum((current / name).is_symlink() for name in names)
        descriptor = os.open(current, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC | os.O_NOFOLLOW)
        try:
            os.fsync(descriptor)
        finally:
            os.close(descriptor)
        directories += 1
    return {'root': str(root), 'files': files, 'directories': directories,
            'symlinks_skipped': symlinks, 'bytes': total_bytes,
            'seconds': time.monotonic() - started}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('target', nargs='?', type=Path)
    target = parser.parse_args().target
    if target is None:
        metadata = subprocess.check_output(
            ['cargo', 'metadata', '--offline', '--locked', '--no-deps', '--format-version', '1'],
            text=True,
        )
        target = Path(json.loads(metadata)['target_directory'])
    print(json.dumps(sync_artifacts(target)))


if __name__ == '__main__':
    main()
