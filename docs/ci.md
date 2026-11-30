# CI execution and performance

CI runs the complete existing verification suite on every pull request and on
pushes to `master`. The stable required-check name remains `verify`. Feature
branches are tested by their pull requests, avoiding duplicate push/PR runs;
`workflow_dispatch` can test a branch without a pull request. A newer update to
the same PR or branch cancels its obsolete run.

## Execution model

1. **Build once.** The `build` job builds the Docker environment and executes
   `scripts/ci-build.sh`. This retains every original default-feature and
   all-feature build, formatting check, Clippy check, Rust test, and build-artifact
   synchronization step. It also tests the CI orchestration itself.
2. **Distribute verified executables.** `scripts/ci-artifacts.py` packages the
   application and all canonical example binaries, with their required local
   shared libraries. Each file has a SHA-256, size, and executable mode in the
   archive manifest. The exact Docker environment from the build job accompanies
   the binaries. Compilation intermediates are not distributed to test jobs.
3. **Run every compatibility check.** Sixteen Actions jobs each run four separate
   Docker containers: 64 shards in total. Each container has its own `/tmp` and
   writable `target`; source files and compiled binaries are mounted read-only.
   Commands inside one container run sequentially.
4. **Check completeness.** The `verify` job requires all 64 unique shard reports,
   matching test-manifest and plan digests, exactly the expected command arguments
   and execution order, and successful exit codes for every command. It also
   requires both upstream job groups to succeed. Missing, cancelled, or failed
   work cannot produce a successful `verify` check.

The reference remains Rust **1.92.0**, Debian **bookworm**, and Vim **8.2.3995**
compiled from the original SHA-256-checked archive. Every test container runs the
reference-version and saved-byte controls before compatibility checks.

## Coverage preservation

The old `scripts/ci.sh` contained 508 compatibility/tooling commands after the
build prerequisites. `scripts/ci-tests.json` preserves all 508 argument lists,
including separate `--bytes`, `--option`, and other invocations of the same script.

Three long-running commands support case-level partitioning:

| Script | Original corpus | CI partitions |
| --- | ---: | ---: |
| `pty-ex.py` | 316 Vim/Rust executions, covering 158 conditions | 16 |
| `differential.py` | 4,120 comparisons | 32 |
| `differential-generated-m2.py` | 10,000 comparisons with the original fixed seed | 32 |

This produces 585 executed commands in distributed CI. Unit tests verify the
original corpus signatures, exact partition coverage, and failure propagation.
Generated M2 keeps the original case IDs for failure minimization. Its internal
worker count is one in distributed CI because containers supply parallelism;
standalone invocation retains its original four-worker default.

The PTY input delays, Escape timeout observations, saved-byte comparisons,
register/mark comparisons, terminal restoration checks, and intentional-difference
assertions are unchanged. No tests are sampled, moved to nightly-only execution,
or passed using cached test results.

The Japanese decoder and encoder checks are one ordered scheduling group. The
encoder consumes `/tmp/rust-vim-japanese-codec-units.json` from the decoder; their
shared container prevents partial reads and redundant corpus generation.

## Caching and build settings

Docker BuildKit caches the pinned environment. Cargo dependencies and build
artifacts are cached separately, keyed by operating system, architecture,
Dockerfile, lockfile, manifests, and commit. Cargo is still invoked on the current
checkout and validates its own fingerprints; cached compilation never replaces
verification.

Only in Actions, the build sets:

```sh
CARGO_INCREMENTAL=0
CARGO_PROFILE_DEV_DEBUG=0
CARGO_PROFILE_TEST_DEBUG=0
```

These omit debug-symbol data and incremental-build storage. They retain the
original debug/test profiles, debug assertions, overflow checks, feature flags,
and strict Clippy warnings. Local development and release profiles are unchanged.
Bump the Cargo cache namespace in the workflow when changing these build settings.

## Running and inspecting checks

The complete local command remains:

```sh
docker build -t rust-vim-ci .
docker run --rm rust-vim-ci
```

On a Linux host with the pinned reference environment:

```sh
sh scripts/ci.sh
```

The single-shard default preserves the original 508-command order and standalone
worker settings. Case partitioning is enabled only when `--shard-count` exceeds one.

For one compatibility shard after building:

```sh
python3 scripts/ci-tests.py --shard-index 0 --shard-count 64 --list
python3 scripts/ci-tests.py --shard-index 0 --shard-count 64
```

Parallel shards require isolated containers because some existing checks use
absolute `/tmp` paths and shared diagnostic paths. `scripts/ci-shards.sh` provides
that isolation. Do not launch several runners against one writable checkout.

Each shard writes a command log and `shard-NNN.json`. Reports are updated after
every command, retain nonzero exit codes and elapsed times, and remain incomplete
if interrupted. A failed command does not skip the rest of its shard. Individual
commands time out after 3,600 seconds and their descendant processes are killed;
a timeout is a failure.

Actions uploads `ci-results-*` even when tests fail. `ci-summary` contains the
successful aggregate and command timing map when all checks pass. To aggregate
locally after downloading the result artifacts:

```sh
python3 scripts/ci-tests.py --verify-results target/ci-results \
  --shard-count 64 --output-dir target/ci-summary
```

The scheduler uses longest-first assignment with stable tie-breaking. Initial
weights include a few observed historical durations and explicit estimates for
the long differential corpora; unknown tests receive a nonzero default weight.
For a measured rebalance, supply the same `--timings` file to **every** shard and
to aggregation. Changing a timing file only on one worker invalidates the plan
digest and fails aggregation. Timings never determine whether a test is run.

When adding a compatibility check, append its full argument list to
`scripts/ci-tests.json`. Update the manifest snapshot in
`scripts/test-ci-tests.py` after reviewing the exact coverage change. When changing
one of the three partitioned corpora, update its corpus snapshot deliberately.

## Measuring the speedup

A **100x end-to-end improvement is a target, not a measured claim**. The 22 CI
runs inspected while preparing this change had no completed successful full-suite
baseline. The historical run
[46393278301](https://github.com/simota/rust-vim/actions/runs/46393278301)
failed after 29m50s, before most checks had run; that duration is not a full-suite
baseline. Its logs show about 74s for Docker construction, 193s for Rust test
compilation, and approximately 450s for `pty-ex.py` alone.

For a valid comparison, run both orchestration versions on the same application
revision and reference environment, require complete success with identical
coverage, and record both cold-cache and warm-cache runs. Compare end-to-end
elapsed time (including build, environment/artifact transfer, queueing, and the
final gate) separately from total runner/container work. Repeat to account for
host scheduling variance. Concurrent-job quotas can reduce realized parallelism.

The aggregate's `test_seconds_sum` is the sum of distributed command durations;
`slowest_shard_seconds` is the slowest compatibility shard. Neither is the old
sequential CI time or the full workflow time, so their ratio must not be reported
as a measured end-to-end speedup.
