#!/bin/sh
set -eu
cargo build --workspace --all-features --locked
cargo build -p rv-engine --example diff-driver --example mark-driver --example byte-motion-driver --locked
cargo build -p rust-vim --example codec-driver --example byte-view-driver --example byte-regex-driver --locked
cargo build -p rust-vim --example clipboard-driver --example ex-driver --example filename-driver --example filename-modifier-driver --example environment-driver --example glob-driver --example glob-path-driver --example shell-glob-driver --example filename-selection-driver --example filename-pattern-driver --example shell-option-driver --example command-screen --example regex-driver --example posix-driver --example incsearch-driver --example keyword-driver --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
python3 scripts/test-differential.py
python3 scripts/test-minimize.py
python3 scripts/pty-smoke.py
python3 scripts/pty-load.py
python3 scripts/pty-save.py
python3 scripts/pty-ex.py
python3 scripts/pty-substitute-confirm.py
python3 scripts/pty-mapping.py
python3 scripts/pty-silent-mapping.py
python3 scripts/pty-ex-history.py
python3 scripts/pty-search.py
python3 scripts/pty-hlsearch.py
python3 scripts/pty-incsearch.py
python3 scripts/pty-expansion-cancel.py
python3 scripts/pty-expansion-cancel.py --option
python3 scripts/differential-ex-edit.py
python3 scripts/differential-ex-lines.py
python3 scripts/differential-ex-transfer.py
python3 scripts/differential-ex-normal.py
python3 scripts/differential-global.py
python3 scripts/differential-mapping.py
python3 scripts/differential-ex-history.py
python3 scripts/differential-visual-case-bytes.py
python3 scripts/differential-substitute.py
python3 scripts/differential-substitute-confirm.py
python3 scripts/differential-substitute-case-bytes.py
python3 scripts/differential-euc-jp.py
python3 scripts/differential-codec.py
python3 scripts/differential-overlong-codec.py
python3 scripts/differential-overlong-motions.py
python3 scripts/differential-overlong-view.py
python3 scripts/differential-overlong-regex.py
python3 scripts/differential-overlong-substitute.py
python3 scripts/differential-search-address.py
python3 scripts/differential-search.py
python3 scripts/differential-ex-read.py
python3 scripts/differential-ex-write-range.py
python3 scripts/differential-ex-absolute.py
python3 scripts/differential-ex-relative.py
python3 scripts/differential-ex-number.py
python3 scripts/differential-ex-patterns.py
python3 scripts/check-filename-modifier-fixtures.py
python3 scripts/differential-filename-paths.py
python3 scripts/differential-filename-relative.py
python3 scripts/differential-filename-environment.py
python3 scripts/differential-glob-components.py
python3 scripts/differential-glob-paths.py
python3 scripts/differential-recursive-globs.py
python3 scripts/differential-shell-globs.py
python3 scripts/differential-filename-selection.py
python3 scripts/differential-filename-patterns.py
python3 scripts/differential-shell-options.py
python3 scripts/differential-typed-options.py
python3 scripts/differential-keyword.py
python3 scripts/differential-keyword-motions.py
python3 scripts/differential-regex.py
python3 scripts/differential-regex-syntax.py
python3 scripts/differential-regex-controls.py
python3 scripts/differential-posix-unicode.py
python3 scripts/differential-regex-composing.py
python3 scripts/differential-regex-nonlinear.py
python3 scripts/differential-word-boundaries.py
python3 scripts/differential-highlights.py
python3 scripts/differential-incsearch.py
python3 scripts/differential-shellcmdflags.py
python3 scripts/pty-key.py
python3 scripts/pty-undo.py
python3 scripts/pty-repeat.py
python3 scripts/pty-macro.py
python3 scripts/pty-interrupt.py
python3 scripts/pty-raw.py
python3 scripts/pty-visual.py
python3 scripts/differential-empty.py
python3 scripts/differential.py
python3 scripts/differential-undo.py
python3 scripts/differential-repeat.py
python3 scripts/differential-macro.py
python3 scripts/differential-raw.py
python3 scripts/differential-visual.py
python3 scripts/differential-visual-objects.py
python3 scripts/differential-visual-counts.py
python3 scripts/differential-mark-commands.py
python3 scripts/differential-file-marks.py
python3 scripts/differential-special-marks.py
python3 scripts/differential-clipboard.py
python3 scripts/pty-clipboard.py
python3 scripts/differential-marks.py
python3 scripts/test-performance.py
python3 scripts/differential-generated-m2.py
