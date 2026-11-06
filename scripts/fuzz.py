#!/usr/bin/env python3
"""各パーサを最低30分ASan付きで走らせ、実行条件・結果・corpusを保存する。"""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('target', choices=['regex_parser', 'ex_parser'])
args = parser.parse_args()
try:
    seconds = int(os.environ.get('RV_FUZZ_SECONDS', '1800'))
except ValueError:
    parser.error('RV_FUZZ_SECONDSは1800以上の整数です')
if seconds < 1800:
    parser.error('各パーサの実行時間は1800秒以上が必要です')
root = Path(__file__).resolve().parent.parent
os.chdir(root)
toolchain = 'nightly-2026-11-06'
output = root / 'target/fuzz-results' / args.target
output.mkdir(parents=True, exist_ok=True)
corpus = root / 'fuzz/corpus' / args.target
corpus.mkdir(parents=True, exist_ok=True)
artifacts = root / 'fuzz/artifacts' / args.target
artifacts.mkdir(parents=True, exist_ok=True)
for seed in (root / 'fuzz/seeds' / args.target).iterdir():
    destination = corpus / ('seed-' + seed.name)
    if not destination.exists():
        shutil.copyfile(seed, destination)

def capture(command):
    return subprocess.check_output(command, text=True).strip()

def save(state):
    temporary = output / 'result.json.tmp'
    temporary.write_text(json.dumps(state, ensure_ascii=False, indent=2))
    temporary.replace(output / 'result.json')

lock = root / 'fuzz/Cargo.lock'
lock_hash = hashlib.sha256(lock.read_bytes()).hexdigest()
# cargo-fuzzには--lockedがないため、事前検査と実行後のhashでlockの不変を確認する。
subprocess.run(['cargo', '+' + toolchain, 'metadata', '--manifest-path', 'fuzz/Cargo.toml', '--locked', '--no-deps', '--format-version', '1'], stdout=subprocess.DEVNULL, check=True)
seed = 2026110701 if args.target == 'regex_parser' else 2026110702
command = ['cargo', '+' + toolchain, 'fuzz', 'run', args.target, str(corpus), '--fuzz-dir', 'fuzz', '--',
           '-max_total_time=' + str(seconds), '-max_len=16384', '-seed=' + str(seed),
           '-timeout=10', '-rss_limit_mb=1024', '-print_final_stats=1', '-artifact_prefix=' + str(artifacts) + '/']
state = {
    'target': args.target, 'status': 'starting', 'command': command, 'cwd': str(root),
    'started': datetime.datetime.now(datetime.timezone.utc).isoformat(),
    'requested_seconds': seconds, 'seed': seed, 'maximum_input_bytes': 16384,
    'rustc': capture(['rustc', '+' + toolchain, '-Vv']),
    'cargo_fuzz': capture(['cargo', '+' + toolchain, 'fuzz', '--version']),
    'commit': capture(['git', 'rev-parse', 'HEAD']), 'lock_sha256': lock_hash,
    'source_sha256': {str(path.relative_to(root)): hashlib.sha256(path.read_bytes()).hexdigest()
                      for crate in ['rv-core', 'rv-regex', 'rv-engine', 'rv-ex']
                      for path in (root / 'crates' / crate / 'src').rglob('*.rs')},
    'target_sha256': hashlib.sha256((root / 'fuzz/fuzz_targets' / (args.target + '.rs')).read_bytes()).hexdigest(),
}
save(state)
start = time.monotonic()
with (output / 'run.log').open('wb') as log:
    process = subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    state.update(status='running', child_pid=process.pid)
    save(state)
    try:
        code = process.wait(timeout=seconds + 600)
    except (subprocess.TimeoutExpired, KeyboardInterrupt):
        try:
            os.killpg(process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            process.wait()
        code = 124
text = (output / 'run.log').read_text(errors='replace')
completed = re.search(r'Done (\d+) runs in (\d+) second', text)
lock_unchanged = hashlib.sha256(lock.read_bytes()).hexdigest() == lock_hash
passed = code == 0 and completed is not None and int(completed[2]) >= seconds and lock_unchanged
state.update(status='passed' if passed else 'failed', returncode=code,
             finished=datetime.datetime.now(datetime.timezone.utc).isoformat(), elapsed_seconds=time.monotonic() - start,
             executions=None if completed is None else int(completed[1]),
             fuzz_seconds=None if completed is None else int(completed[2]), lock_unchanged=lock_unchanged,
             corpus_files=sum(path.is_file() for path in corpus.iterdir()),
             artifact_files=sum(path.is_file() for path in artifacts.iterdir()))
save(state)
print(json.dumps(state, ensure_ascii=False), flush=True)
raise SystemExit(0 if passed else 1)
