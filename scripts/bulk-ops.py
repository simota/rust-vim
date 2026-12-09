#!/usr/bin/env python3
"""Time whole-buffer edits and searches to completion, comparing binaries.

Each sample opens the fixture in a fresh 80x24 PTY session, runs the
scenario's preparation keys and waits until they settle, then writes the final
keys and records the time until the last frame before QUIET seconds without
output. Multi-frame commands such as :g draw intermediate frames while they
run, so the first frame is not their end; the quiet period must be longer than
the longest pause between frames. Binaries alternate within each round (ABAB,
then BABA), so drift on a shared host affects both alike. Peak RSS is VmHWM of
the editor just before it quits.

Example (the base binary built from another worktree):
  scripts/bulk-ops.py --size 100000000 --rounds 5 target/base/release/rust-vim \\
      target/release/rust-vim --json target/performance/bulk-ops.json
"""
import argparse
import json
import os
from pathlib import Path
import select
import statistics
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
import performance as P  # noqa: E402

# name -> (preparation keys, final keys). Fixture lines all contain "abc" and
# "ABC"; 50% puts the cursor in the middle of the file.
SCENARIOS = {
    'substitute-all': ('', ':%s/abc/xyz/g\r'),
    'substitute-undo': (':%s/abc/xyz/g\r', 'u'),
    'shift-right': ('', '>G'),
    'shift-left': ('>G', '<G'),
    'uppercase': ('', 'gUG'),
    'global-delete': ('', ':g/ABC/d\r'),
    'global-substitute': ('', ':g/ABC/s/a/b/\r'),
    'star-middle': ('50%w', '*'),
    'hash-middle': ('50%w', '#'),
    'next-middle': ('50%w*', 'n'),
    'previous-middle': ('50%w*', 'N'),
    'search-miss-middle': ('50%', '/zzzq\r'),
    'backward-miss-middle': ('50%', '?zzzq\r'),
    'ex-address-middle': ('50%', ':/ABC/\r'),
    'normal-append': ('', ':%norm Ax\r'),
    'join-all': ('', ':%j\r'),
    'uppercase-undo': ('gUG', 'u'),
    'global-delete-undo': (':g/ABC/d\r', 'u'),
    'join-undo': (':%j\r', 'u'),
    'normal-append-undo': (':%norm Ax\r', 'u'),
}


def settle(session, keys, quiet):
    """Write keys; return ns from the write to the last frame before `quiet`
    seconds of silence (counted only after the first frame), or None."""
    session.pending.clear()
    start = time.perf_counter_ns()
    os.write(session.master, keys.encode())
    last = None
    while True:
        framed = P.FRAME.search(session.pending) is not None
        if not select.select([session.master], [], [], quiet if framed else 1800)[0]:
            return None if last is None else last - start
        session.pending.extend(os.read(session.master, 65536))
        last = time.perf_counter_ns()


def drain(session, quiet):
    """Read output until `quiet` seconds pass without any."""
    while select.select([session.master], [], [], quiet)[0]:
        session.pending.extend(os.read(session.master, 65536))


def peak_rss_kib(pid):
    for line in Path(f'/proc/{pid}/status').read_text().splitlines():
        if line.startswith('VmHWM:'):
            return int(line.split()[1])
    return None


def cpu_seconds(pid):
    """User plus system CPU time of all the editor's threads so far."""
    fields = Path(f'/proc/{pid}/stat').read_text().rsplit(')', 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf('SC_CLK_TCK')


def sample(binary, home, fixture, prep, final, quiet):
    with P.Session(binary, home, fixture) as session:
        session.loaded()
        drain(session, 0.3)
        if prep:
            settle(session, prep, quiet)
        cpu_before = cpu_seconds(session.process.pid)
        elapsed = settle(session, final, quiet)
        # Background work (journal, syntax) that the final keys started is
        # counted as long as it finishes within the quiet period.
        cpu = cpu_seconds(session.process.pid) - cpu_before
        screen = P.ANSI.sub(b'', bytes(session.pending))[-80:]
        rss = peak_rss_kib(session.process.pid)
        # Leave any pending prompt or Visual state before :q!.
        os.write(session.master, b'\x1b\x1b')
        drain(session, 0.3)
    return elapsed, rss, screen, cpu


def summary(values):
    values = sorted(values)
    return {'n': len(values), 'mean': statistics.fmean(values),
            'median': statistics.median(values),
            'stdev': statistics.stdev(values) if len(values) > 1 else 0.0,
            'min': values[0], 'max': values[-1]}


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('binaries', nargs='+', type=Path)
    parser.add_argument('--profile', choices=P.PROFILES, default='ascii-lines')
    parser.add_argument('--size', type=int, default=P.SIZE_BYTES)
    parser.add_argument('--rounds', type=int, default=3)
    parser.add_argument('--quiet', type=float, default=2.0,
                        help='seconds without output that end a sample')
    parser.add_argument('--scenario', action='append', choices=sorted(SCENARIOS),
                        help='run only these (repeatable); default all')
    parser.add_argument('--json', type=Path, help='write raw samples here')
    args = parser.parse_args()
    binaries = [binary.resolve(strict=True) for binary in args.binaries]
    names = args.scenario or list(SCENARIOS)
    results = {name: {str(binary): {'ms': [], 'rss_kib': [], 'cpu_s': []}
                      for binary in binaries}
               for name in names}
    with tempfile.TemporaryDirectory(prefix='rv-bulk-ops-') as directory:
        root = Path(directory)
        (root / 'home').mkdir()
        fixture = root / args.profile
        P.write_fixture(fixture, args.profile, args.size)
        for name in names:
            prep, final = SCENARIOS[name]
            for round_index in range(args.rounds):
                order = binaries if round_index % 2 == 0 else binaries[::-1]
                for binary in order:
                    elapsed, rss, screen, cpu = sample(binary, root / 'home', fixture,
                                                       prep, final, args.quiet)
                    if elapsed is None:
                        raise SystemExit(f'{name}: no frame from {binary}')
                    entry = results[name][str(binary)]
                    entry['ms'].append(elapsed / 1e6)
                    entry['rss_kib'].append(rss)
                    entry['cpu_s'].append(cpu)
                    entry['screen'] = screen.decode('utf-8', 'replace')
            cells = []
            for binary in binaries:
                stats = summary(results[name][str(binary)]['ms'])
                cells.append(f"{stats['mean']:9.1f} ±{stats['stdev']:7.1f} "
                             f"[{stats['min']:.1f}-{stats['max']:.1f}] "
                             f"rss {max(results[name][str(binary)]['rss_kib']) / 1024:.0f}M "
                             f"cpu {statistics.fmean(results[name][str(binary)]['cpu_s']):.2f}s")
            print(f'{name:22s} ' + ' | '.join(cells), flush=True)
    if args.json:
        args.json.parent.mkdir(parents=True, exist_ok=True)
        args.json.write_text(json.dumps({
            'profile': args.profile, 'size': args.size, 'rounds': args.rounds,
            'quiet': args.quiet, 'binaries': [str(binary) for binary in binaries],
            'results': results}, indent=1))


if __name__ == '__main__':
    main()
