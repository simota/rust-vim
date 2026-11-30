#!/usr/bin/env bash
# Each worker gets its own container, /tmp, and writable target directory.
# Only the already verified application and driver binaries are shared read-only.
set -euo pipefail
if [[ $# != 3 || ! $1 =~ ^[0-9]+$ || ! $2 =~ ^[0-9]+$ || ! $3 =~ ^[0-9]+$ ]]; then
    echo 'usage: bash scripts/ci-shards.sh MATRIX_INDEX MATRIX_COUNT WORKERS' >&2
    exit 2
fi
matrix_index=$1
matrix_count=$2
workers=$3
if (( matrix_count < 1 || workers < 1 || matrix_index >= matrix_count )); then
    echo 'invalid shard configuration' >&2
    exit 2
fi
root=$(pwd -P)
shard_count=$((matrix_count * workers))
image=${RV_CI_IMAGE:-rust-vim-ci-environment}
mkdir -p target/ci-shards
pids=()
containers=()
cleanup() {
    if ((${#containers[@]})); then
        docker rm --force "${containers[@]}" >/dev/null 2>&1 || true
    fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
for ((worker = 0; worker < workers; worker++)); do
    index=$((matrix_index * workers + worker))
    directory="$root/target/ci-shards/shard-$index"
    mkdir -p "$directory/debug" "$directory/ci-results"
    container="rust-vim-ci-${GITHUB_RUN_ID:-local}-${GITHUB_RUN_ATTEMPT:-1}-$index"
    containers+=("$container")
    docker run --rm --name "$container" \
        --mount "type=bind,source=$root,target=/workspace,readonly" \
        --mount "type=bind,source=$directory,target=/workspace/target" \
        --mount "type=bind,source=$root/target/debug,target=/workspace/target/debug,readonly" \
        "$image" sh -c '
            unset DISPLAY SESSION_MANAGER
            python3 scripts/check-vim-reference.py &&
            python3 scripts/ci-tests.py "$@"
        ' sh --shard-index "$index" --shard-count "$shard_count" \
        --output-dir target/ci-results \
        >"$directory/ci-results/container.log" 2>&1 &
    pids+=("$!")
done
status=0
for ((worker = 0; worker < workers; worker++)); do
    index=$((matrix_index * workers + worker))
    if wait "${pids[$worker]}"; then
        echo "Shard $index/$shard_count passed"
    else
        echo "Shard $index/$shard_count failed" >&2
        tail -n 120 "$root/target/ci-shards/shard-$index/ci-results/container.log" >&2
        status=1
    fi
done
exit "$status"
