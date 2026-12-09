#!/usr/bin/env python3
"""Check that `:g/ABC/s/a/b/` writes the same file in each binary and that
the result matches an independent model (on each line containing ABC, the
first `a` becomes `b`), and that undo restores the original and redo
reapplies it.

Example:
  scripts/global-substitute-equivalence.py --size 10000000 \
      target/base/release/rust-vim target/release/rust-vim
"""

import argparse
import hashlib
import os
from pathlib import Path
import select
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
import performance as P  # noqa: E402


def drain(session, quiet):
    while select.select([session.master], [], [], quiet)[0]:
        session.pending.extend(os.read(session.master, 65536))


def wait_for(path, previous, timeout=600):
    """Wait until `path` exists with a changed mtime and a stable size."""
    deadline = time.time() + timeout
    while time.time() < deadline:
        if path.exists() and path.stat().st_mtime_ns != previous:
            size = path.stat().st_size
            time.sleep(0.5)
            if path.stat().st_size == size:
                return
        time.sleep(0.2)
    raise SystemExit(f'timed out waiting for {path}')


def run(binary, home, fixture, out):
    outputs = {}
    with P.Session(binary, home, fixture) as session:
        session.loaded()
        drain(session, 0.3)
        for name, keys in (('after', ':g/ABC/s/a/b/\r'), ('undo', 'u'), ('redo', '\x12')):
            os.write(session.master, keys.encode())
            drain(session, 2.0)
            target = out / f'{name}.txt'
            os.write(session.master, f':w! {target}\r'.encode())
            wait_for(target, None)
            drain(session, 0.5)
            outputs[name] = target.read_bytes()
        os.write(session.master, b'\x1b\x1b')
        drain(session, 0.3)
    return outputs


def model(original):
    lines = original.split(b'\n')
    return b'\n'.join(line.replace(b'a', b'b', 1) if b'ABC' in line else line for line in lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--profile', default='ascii-lines')
    parser.add_argument('--size', type=int, default=10_000_000)
    parser.add_argument('binaries', nargs='+')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        fixture = root / args.profile
        P.write_fixture(fixture, args.profile, args.size)
        original = fixture.read_bytes()
        expected = model(original)
        changed = sum(1 for a, b in zip(original.split(b'\n'), expected.split(b'\n')) if a != b)
        print(f'fixture {len(original)} bytes, {changed} lines changed by the model')
        ok = True
        for index, binary in enumerate(args.binaries):
            out = root / f'out{index}'
            out.mkdir()
            got = run(binary, root / 'home', fixture, out)
            for name, want in (('after', expected), ('undo', original), ('redo', expected)):
                same = got[name] == want
                ok &= same
                digest = hashlib.sha256(got[name]).hexdigest()[:16]
                print(f'{binary}: {name:5} sha256 {digest} {"matches" if same else "DIFFERS from"} model')
    print('OK' if ok else 'FAILED')
    return 0 if ok else 1


if __name__ == '__main__':
    sys.exit(main())
