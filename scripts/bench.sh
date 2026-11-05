#!/bin/sh
# Criterionの傾向と個別測定の性能ゲートを両方実行する。
set -eu
performance_samples=100
performance_output=target/performance/observations.json
case "${1-}" in
    '') ;;
    --diagnostic)
        performance_samples=2
        performance_output=target/performance/diagnostic.json
        echo 'Diagnostic run: fewer than 100 samples; this does not satisfy the performance gate.' >&2
        ;;
    *) echo 'usage: scripts/bench.sh [--diagnostic]' >&2; exit 2 ;;
esac
cargo build --release --workspace --all-features --locked
cargo bench --workspace --all-features --no-run --locked
performance_status=0
if [ "$performance_samples" -eq 100 ]; then
    python3 scripts/performance.py --samples "$performance_samples" --output "$performance_output" --gate || performance_status=$?
    cargo bench --workspace --all-features --locked || performance_status=1
else
    python3 scripts/performance.py --samples "$performance_samples" --output "$performance_output" || performance_status=$?
    cargo bench --workspace --all-features --locked -- --test || performance_status=1
fi
exit "$performance_status"
