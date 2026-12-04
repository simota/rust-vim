# Build and compatibility checks

## GitHub Actions

The `CI` workflow (`.github/workflows/ci.yml`) runs the `build` job on pull
requests, pushes to `main`, and manual dispatch. It installs Rust 1.92.0 on
Ubuntu, runs `scripts/check-project-invariants.py`, and runs
`cargo build --workspace --all-features --locked`. A green job confirms only
that these two steps succeeded: formatting, Clippy, Rust tests, and the Vim
comparisons run only in the local verification below.

Parser fuzzing (`Parser fuzzing`, `.github/workflows/fuzz.yml`) and
performance measurement (`Performance measurement`,
`.github/workflows/performance.yml`) run only when dispatched manually. Their
nightly schedules were removed in `a73ee4a`.

## Full local verification

Run from the repository root. The image includes the checkout, Rust 1.92.0
and Vim 8.2.3995 built from a SHA-256-checked archive on Debian bookworm.
Mount the results directory to retain compatibility logs after the container
exits.

```sh
docker build -t rust-vim-ci .
mkdir -p target/ci-results
docker run --rm -v "$PWD/target/ci-results:/workspace/target/ci-results" rust-vim-ci
```

The image runs `sh scripts/ci.sh`. You can run that command directly on Linux
with the Dockerfile's toolchain, packages and reference Vim. It has two phases.

1. `scripts/ci-build.sh` checks the verification tooling and reference Vim,
   builds the editor and test drivers, checks formatting and Clippy, and runs
   the Rust workspace tests with all features.
2. `scripts/ci-tests.py` executes the commands in `scripts/ci-tests.json` in
   manifest order. The runner records each command's output under
   `target/ci-results/logs/` and updates `shard-000.json` after each command.
   It completes the remaining commands after a failure and returns a nonzero
   exit status if any failed.

## Checking a window change

In the reference Linux environment, the integration tests exercise the Ex
command and editor-event paths. The PTY comparisons exercise the terminal
executable, decode its screen, and compare results with Vim. For a change to
split or tab closing, run:

```sh
cargo test -p rv-ex --test split_close --test split_layout --test tabnew --locked
cargo test -p rv-engine --test save --locked
cargo test -p rv-ex --test focus_file_stat --locked
python3 scripts/check-vim-reference.py
cargo build -p rust-vim --bin rust-vim --example command-screen --locked
python3 scripts/pty-split-close.py
python3 scripts/pty-tabs.py
```

To find the other commands and arguments in the compatibility suite, run
`python3 scripts/ci-tests.py --list`.

Some comparison scripts are not in `scripts/ci-tests.json`, so `scripts/ci.sh`
does not run them:

- Run by a Rust test instead: `pty-recover.py` (from
  `crates/rust-vim/tests/recovery.rs`).
- Run by hand for the feature records that cite them:
  `differential-everyday.py`, `differential-everyday-ex.py` and
  `pty-everyday.py` ([everyday vocabulary](everyday-vocabulary-plan.md));
  `differential-errorformat.py`, `pty-quickfix.py` and
  `pty-quickfix-session.py` ([quickfix](quickfix-plan.md));
  `pty-lsp-rust-analyzer.py`, which needs an installed rust-analyzer
  ([LSP](lsp-feedback-loop-plan.md)); `differential-fuzz.py` and
  `differential-received-characters.py` ([bug ledger](bug-ledger.md)).
- Not run by any entry point: `pty-filter-footer.py` and
  `pty-read-file-report.py`. Their progress-log entries call them permanent,
  but they were never added to the manifest; adding them needs a run against
  pinned Vim first.

When adding a command to the suite, record its full argument list in
`scripts/ci-tests.json`, review the change to the inventory snapshot in
`scripts/test-ci-tests.py`, and run that test.

For changes to buffer deletion or commands that resume after file I/O, use
these additional checks in the same environment.

```sh
cargo test -p rv-ex --test multi_file_workflow --test edit --test read_as_edit --test execution --test write_continuation --locked
python3 scripts/pty-buffers.py
python3 scripts/pty-autowrite.py
```

The Rust tests hold the I/O reply while changing the source text, changing
only its file format, or editing a second buffer in another window. Deliver
success, failure and late replies through `Editor::handle` to check which
buffer remains modified and where the next Ex command runs. For a deletion,
check the buffer list and reopen the alternate file with `:buffer #`. The PTY
cases compare the bytes written to each file with Vim.

## Optional local sharding

After `sh scripts/ci-build.sh` has populated `target/debug` in the reference
Linux environment, the shard launcher can run those binaries in parallel.
Use Linux binaries built for the same architecture as the Docker image. For
example, from the checkout containing those build outputs, run:

```sh
docker build --target ci-environment -t rust-vim-ci-environment .
bash scripts/ci-shards.sh 0 1 4
python3 scripts/ci-tests.py --verify-results target/ci-shards \
  --shard-count 4 --output-dir target/ci-summary
```

Use a fresh shard results directory for each plan. Each container has its
own `/tmp` and writable output directory. This keeps tests that use fixed
temporary paths independent. The scheduler keeps the Japanese codec decoder
and encoder together because the encoder consumes the decoder's observations.

Aggregation checks the plan and manifest digests, shard indices, command
arguments, order, and exit codes, and requires a completed report from every
shard. A successful aggregate writes `summary.json` and `timings.json` to
the selected output directory.
