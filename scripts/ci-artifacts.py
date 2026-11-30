#!/usr/bin/env python3
"""Package only the binaries needed by the Python CI suite, with an integrity manifest."""

import argparse
import gzip
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
import re
import stat
import subprocess
import tarfile
import tempfile


MANIFEST = 'target/ci-runtime-manifest.json'
ROOT = Path(__file__).resolve().parent.parent


def required_binaries(root):
    """Cargo's canonical example names include screen helpers as well as drivers."""
    examples = sorted(root.glob('crates/*/examples/*.rs'))
    if not examples:
        raise ValueError('no example sources found in repository: ' + str(root))
    names = [source.stem for source in examples]
    if len(names) != len(set(names)):
        raise ValueError('example names must be unique across the workspace')
    return [PurePosixPath('target/debug/rust-vim')] + [
        PurePosixPath('target/debug/examples') / name for name in sorted(names)
    ]


def regular_file(root, relative, *, executable=False):
    if relative.is_absolute() or '..' in relative.parts:
        raise ValueError('artifact must be a repository-relative path: ' + str(relative))
    path = root / relative
    try:
        for parent in path.parents:
            if parent == root:
                break
            if not stat.S_ISDIR(parent.lstat().st_mode):
                raise ValueError('artifact parent must be a real directory: ' + str(parent))
        info = path.lstat()
    except FileNotFoundError as error:
        raise ValueError('required build artifact is missing: ' + str(relative)) from error
    if not stat.S_ISREG(info.st_mode):
        raise ValueError('artifact must be a regular file, not a link: ' + str(relative))
    if executable and (not info.st_mode & 0o111 or not os.access(path, os.X_OK)):
        raise ValueError('required binary is not executable: ' + str(relative))
    return info


def runtime_libraries(root, binaries):
    """ldd reports transitive runtime dependencies; compiler-only proc macros are omitted.

    System/toolchain libraries are supplied by the identical Docker image in all jobs.
    A missing dependency fails packaging rather than creating an unusable archive.
    """
    libraries = set()
    for binary in binaries:
        result = subprocess.run(
            ['ldd', str(root / binary)], capture_output=True, text=True, timeout=30,
            env={**os.environ, 'LC_ALL': 'C'},
        )
        output = result.stdout + result.stderr
        if '=> not found' in output:
            raise ValueError('unresolved runtime dependency for ' + str(binary) + ': ' + output.strip())
        if result.returncode and not any(message in output for message in (
                'not a dynamic executable', 'statically linked')):
            raise ValueError('cannot inspect runtime dependencies for ' + str(binary) + ': ' + output.strip())
        for line in output.splitlines():
            match = re.search(r'=>\s+(/.*?)\s+\(', line) or re.match(r'\s*(/.*?)\s+\(', line)
            if match is None:
                continue
            library = Path(os.path.normpath(match.group(1)))
            if not library.is_relative_to(root):
                continue
            relative = PurePosixPath(library.relative_to(root).as_posix())
            if not relative.is_relative_to(PurePosixPath('target/debug')) or not re.search(r'\.so(?:\.\d+)*$', relative.name):
                raise ValueError('unexpected repository runtime dependency: ' + str(relative))
            regular_file(root, relative)
            libraries.add(relative)
    return sorted(libraries)


class HashingReader:
    def __init__(self, stream):
        self.stream = stream
        self.digest = hashlib.sha256()

    def read(self, size=-1):
        data = self.stream.read(size)
        self.digest.update(data)
        return data


def pack(root, output):
    root = Path(root).resolve(strict=True)
    binaries = required_binaries(root)
    for binary in binaries:
        regular_file(root, binary, executable=True)
    libraries = runtime_libraries(root, binaries)
    paths = binaries + libraries
    output = Path(output).absolute()
    if output.resolve() in {(root / path).resolve() for path in paths}:
        raise ValueError('archive must not overwrite a runtime artifact')
    output.parent.mkdir(parents=True, exist_ok=True)
    manifest = {'version': 1, 'binaries': [str(path) for path in binaries], 'files': []}
    temporary = None
    try:
        with tempfile.NamedTemporaryFile(prefix='.ci-runtime-', suffix='.tar.gz', dir=output.parent, delete=False) as raw:
            temporary = Path(raw.name)
            # Fast compression; no gzip filename/time or host ownership in the archive.
            with gzip.GzipFile(filename='', fileobj=raw, mode='wb', compresslevel=1, mtime=0) as compressed:
                with tarfile.open(fileobj=compressed, mode='w', format=tarfile.PAX_FORMAT) as archive:
                    for relative in paths:
                        expected = regular_file(root, relative, executable=relative in binaries)
                        descriptor = os.open(root / relative, os.O_RDONLY | os.O_CLOEXEC | os.O_NOFOLLOW | os.O_NONBLOCK)
                        with os.fdopen(descriptor, 'rb') as stream:
                            opened = os.fstat(stream.fileno())
                            if not stat.S_ISREG(opened.st_mode) or (opened.st_dev, opened.st_ino) != (expected.st_dev, expected.st_ino):
                                raise ValueError('artifact changed while opening: ' + str(relative))
                            member = tarfile.TarInfo(str(relative))
                            member.size = opened.st_size
                            member.mode = stat.S_IMODE(opened.st_mode)
                            reader = HashingReader(stream)
                            archive.addfile(member, reader)
                            after = os.fstat(stream.fileno())
                            if (after.st_size, after.st_mtime_ns) != (opened.st_size, opened.st_mtime_ns):
                                raise ValueError('artifact changed while packaging: ' + str(relative))
                            manifest['files'].append({
                                'path': str(relative), 'size': member.size,
                                'mode': member.mode, 'sha256': reader.digest.hexdigest(),
                                'kind': 'binary' if relative in binaries else 'library',
                            })
                    payload = (json.dumps(manifest, sort_keys=True, indent=2) + '\n').encode()
                    member = tarfile.TarInfo(MANIFEST)
                    member.size = len(payload)
                    member.mode = 0o644
                    archive.addfile(member, io.BytesIO(payload))
            # Docker builds run as root, while Actions uploads as the runner
            # user. NamedTemporaryFile starts at 0600; publish a readable bundle.
            os.fchmod(raw.fileno(), 0o644)
            raw.flush()
            os.fsync(raw.fileno())
        os.replace(temporary, output)
        temporary = None
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)
    return {'archive': str(output), 'binaries': len(binaries), 'libraries': len(libraries),
            'uncompressed_bytes': sum(item['size'] for item in manifest['files']),
            'archive_bytes': output.stat().st_size}


def verify(root, archive_path):
    expected_binaries = {str(path) for path in required_binaries(Path(root).resolve(strict=True))}
    with tarfile.open(archive_path, 'r:gz') as archive:
        members = {}
        for member in archive:
            path = PurePosixPath(member.name)
            if not member.isfile() or path.is_absolute() or '..' in path.parts or str(path) != member.name:
                raise ValueError('unsafe archive member: ' + member.name)
            if member.name in members:
                raise ValueError('duplicate archive member: ' + member.name)
            members[member.name] = member
        if MANIFEST not in members or members[MANIFEST].size > 1024 * 1024:
            raise ValueError('runtime manifest is missing or too large')
        with archive.extractfile(members[MANIFEST]) as stream:
            manifest = json.load(stream)
        if manifest.get('version') != 1 or set(manifest.get('binaries', [])) != expected_binaries:
            raise ValueError('runtime manifest does not contain the required binaries')
        records = manifest.get('files', [])
        paths = [record['path'] for record in records]
        if len(paths) != len(set(paths)) or set(paths) | {MANIFEST} != set(members) or MANIFEST in paths:
            raise ValueError('archive members do not match the runtime manifest')
        if not expected_binaries <= set(paths):
            raise ValueError('required binary is missing from archive')
        libraries = 0
        for record in records:
            member = members[record['path']]
            path = PurePosixPath(member.name)
            if member.size != record['size'] or member.mode != record['mode']:
                raise ValueError('artifact size or permissions differ: ' + member.name)
            if member.name in expected_binaries:
                if record['kind'] != 'binary' or not member.mode & 0o111:
                    raise ValueError('required binary is not executable: ' + member.name)
            else:
                if record['kind'] != 'library' or not path.is_relative_to(PurePosixPath('target/debug')) or not re.search(r'\.so(?:\.\d+)*$', path.name):
                    raise ValueError('unexpected runtime artifact: ' + member.name)
                libraries += 1
            with archive.extractfile(member) as stream:
                digest = hashlib.file_digest(stream, 'sha256').hexdigest()
            if digest != record['sha256']:
                raise ValueError('artifact checksum differs: ' + member.name)
    return {'archive': str(archive_path), 'verified': True,
            'binaries': len(expected_binaries), 'libraries': libraries}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    package = commands.add_parser('pack', help='package application/examples and their runtime libraries')
    package.add_argument('--root', type=Path, default=ROOT)
    package.add_argument('--output', type=Path, required=True)
    check = commands.add_parser('verify', help='verify archive completeness, permissions and checksums')
    check.add_argument('--root', type=Path, default=ROOT)
    check.add_argument('--archive', type=Path, required=True)
    args = parser.parse_args()
    try:
        result = pack(args.root, args.output) if args.command == 'pack' else verify(args.root, args.archive)
    except (OSError, ValueError, KeyError, TypeError, tarfile.TarError, subprocess.SubprocessError) as error:
        parser.exit(1, 'CI runtime artifact: ' + str(error) + '\n')
    print(json.dumps(result, sort_keys=True))


if __name__ == '__main__':
    main()
