#!/bin/sh
set -eu
unset DISPLAY SESSION_MANAGER
python3 scripts/check-project-invariants.py
python3 scripts/test-check-project-invariants.py
python3 scripts/test-ci-tests.py
python3 scripts/test-ci-shards.py
python3 scripts/test-ci-artifacts.py
python3 scripts/test-pty-ex-sharding.py
python3 scripts/test-differential-sharding.py
python3 scripts/check-vim-reference.py
cargo build --workspace --all-features --locked
cargo build -p rust-vim --no-default-features --locked
cargo build -p rv-engine --example diff-driver --example mark-driver --example byte-motion-driver --locked
cargo build -p rust-vim --example codec-driver --example byte-view-driver --example byte-regex-driver --locked
cargo build -p rust-vim --example filename-substitution-driver --locked
cargo build -p rust-vim --example clipboard-driver --example ex-driver --example filename-driver --example filename-modifier-driver --example environment-driver --example glob-driver --example glob-path-driver --example shell-glob-driver --example filename-selection-driver --example filename-pattern-driver --example shell-option-driver --example shell-command-driver --example filter-command-driver --example input-driver --example terminal-settings-driver --example named-input-driver --example raw-input-driver --example terminal-app-driver --example cooked-terminal-driver --example ambiwidth-screen --example command-screen --example history-screen --example history-time-driver --example regex-driver --example posix-driver --example incsearch-driver --example keyword-driver --locked
cargo build -p rust-vim --example filter-input-driver --all-features --locked
cargo build -p rust-vim --example interactive-viewport-driver --all-features --locked
cargo build -p rust-vim --example command-wrap-screen --example errorformat-driver --example everyday-driver --example mapping-state-driver --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
python3 scripts/test-sync-build-artifacts.py
cargo test --workspace --all-features --locked --no-run
python3 scripts/sync-build-artifacts.py
cargo test --workspace --all-features --locked
