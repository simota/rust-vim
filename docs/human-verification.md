# Awaiting human verification

## M0 CI

Leave the following items `[ ]` because they require an actual CI run. Since `a73ee4a` the hosted `CI` workflow only builds the workspace, so it cannot satisfy them as configured; closing them needs either a hosted job that runs these checks or an owner decision to accept the local Docker run instead.

- Pin Vim 8.2 in the CI image
- Run `cargo test` in CI on every commit
- Pass one comparison against Vim in CI

Locally, `sh scripts/ci.sh` ran to completion with exit code 0 in a fresh clone of `a88eaf5` using pinned Vim 8.2.3995. It ran the build, formatting checks, Clippy, 2,995 Rust tests, save fault injection, terminal tests, and differential tests against pinned Vim. The Dockerfile pins the Vim 8.2.3995 source by SHA-256 and uses the same CI script. [Full CI verification record](../target/verification/release-a88eaf54a71a1b2a7749e5f5c33fb33e9a82c516/ci.log)

Reference version note. Older local runs used /usr/bin/vim with Ubuntu security patches. Because count boundaries differ from upstream 3995, check-vim-reference.py now requires patch range 1-3995 and a saved-byte control, which `scripts/ci-build.sh` (the first phase of `scripts/ci.sh`) runs before building. Select a vim on PATH built from source with the same SHA as the Dockerfile. Earlier Ubuntu successes remain evidence for that build only. Full CI verification against upstream remains local work and adds no item awaiting human verification.

When the executable hash differs from the one used to capture fixtures, the Unicode shell conversion CI test checks the same version and saved bytes for the target executable. It cross-checks execution path, hash, and attributes with the check results, applies 756 fixed expectations and save protections, and checks hashes before and after execution. Standalone execution requires the capture-time hash. Specify `--verify-reference-build` to use the same checks as CI.

Locally, we built the Dockerfile from tracked files at `a88eaf5`, reusing cached dependency and Vim layers. Hashes of all 1,560 tracked files in the image matched the commit, and 4 saved-byte controls matched with pinned Vim 8.2.3995. All 2,995 Rust tests passed in a container without a controlling terminal or `TERM`, with 0 failed and 0 ignored. [Docker verification record](../target/verification/release-a88eaf54a71a1b2a7749e5f5c33fb33e9a82c516/docker/)

Local Docker verification at `9e5daca` launched that commit's executable and scripts as UID 0 and compared 29 save errors and 99 read errors. Diagnostics, save results, and verification file permissions matched after dropping child processes to UID/GID 65534. [Permission test record](../target/verification/release-9e5dacad1b11df7a3b148512e9d50402310c0831/exact-preflight/container-permissions/container-root-complete.tsv)

Local full CI follow-up on 2026-11-16. The original job on pinned 30d7062 exited 1 on an assertion in the 757 encoding-name comparisons. The final audit found 0 differences across 1144 source/39 runtime/5 helper files, but full CI failed. All 757 fenc and empty-text observations matched with 0 Native errors, but the assertion expected Root's normal [New] report to be empty. The candidate that captured normal reports from Native PTY in Normal mode passed all original 757 inputs and also required equality with the original batch's input/fenc/error/text. After updating the permanent script, we verified the original 757 failures became 757 matches and that 2319 standard Rust tests passed on the current version. The same comparison subsequently passed in local full CI at `a88eaf5`.

Manual steps. Since `a73ee4a` the hosted `CI` workflow only builds the workspace (see [ci.md](ci.md#github-actions)), so it cannot confirm this item. Run `docker build -t rust-vim-ci .` and `docker run --rm rust-vim-ci` on a Linux host and confirm from the logs that both succeed, the Vim version is pinned, and the saved-byte controls and differential tests pass. This work does not push or publish externally.

## M1 nightly performance measurement

- Run nightly performance measurement in CI

Substitute verification. We created the performance workflow (then `.github/workflows/nightly.yml`, now `.github/workflows/performance.yml`) and ran the same `sh scripts/bench.sh` locally with exit 0. The release build with all features passed the performance gates for all 10 conditions × 100 samples, including 3 types of 100 MB files, and all 10 Criterion measurements. Maximum startup time was 2.993 ms, open time was 219.110 ms, and maximum input p99 was 0.715 ms. Details and all samples are in performance.md/performance-indexed.json.

Manual steps. Dispatch the GitHub Actions `Performance measurement` workflow manually; its nightly schedule was removed in `a73ee4a`, so a recurring nightly run needs the schedule to be restored first. Confirm job success and that observations.json in the performance artifact contains all 10 conditions, at least 100 samples each, and passed=true, along with Criterion results. This work did not run or submit the workflow.

## M3 nightly parser fuzzing

In substitute verification for the release candidate, the pinned `920f13e` regex and Ex parsers ran with ASan for 1,801 seconds each. They processed 2,087,417 and 18,680,013 cases, both exited 0, and produced 0 failure artifacts. Targets, parser runtime source, and lockfile matched the current candidate. [Local measurements](../target/verification/fuzz-920f13eb14c3be5ee8c2a9aaddb316b3d2d1e617/).

- Run the regex and Ex parsers in nightly CI

Initial substitute verification (historical). We ran `python3 scripts/fuzz.py <target>`, as in `.github/workflows/fuzz.yml`, on Linux for 1801 seconds each. Both passed with exit code 0. regex_parser ran 6,158,417 times and ex_parser 12,307,322 times, with maximum RSS 799/514 MiB and 0 failure artifacts each. We used ASan, debug assertions, and overflow checks, and saved source/target/lock hashes, conditions, and results in `target/fuzz-results/`. The runner rejects durations below 1800 seconds, and a fixed-input reproduction does not count as a successful 30-minute run. Keep the 32 initial seeds and updated corpus. We fixed the first AST root depth-limit violation while preserving the same seed alongside a regression test, then verified it with a 30-minute run.

Reverification on 2026-11-16. In an independent checkout of commit `9f11802`, we ran both sequentially with the original 30-minute duration, 16 KiB input limit, 10-second per-input timeout, and 1024 MiB RSS limit, preserving the seed/target/assertions.

| Target | libFuzzer runtime (seconds) | Executions | Peak RSS | Failure artifacts |
| --- | ---: | ---: | ---: | ---: |
| regex_parser | 1801 | 8,043,311 | 676 MiB | 0 |
| ex_parser | 1801 | 21,829,461 | 518 MiB | 0 |

Both passed and exited 0. We verified actual build flags for ASan/debug assertions and the executed ELFs. The 1146 source files, 2 executables, supervisor helper, and lockfile were unchanged. The 41,563/23,704 initial corpus entries had 0 missing or changed files. We also added the 968/2031 new entries to Root's corpora, reaching 42,531/25,735. At acceptance, source changes through e78f492 were limited to Engine filename registers and Ex execution, with parser definitions/targets/lock unchanged. CI for the entire latest commit and remote nightly runs require separate verification. All source, executables, final corpora, results, and raw logs are in [reverification evidence](../target/verification/parser-fuzz-9f11802.tar.gz) (SHA256 `4ef6767a55658d99d7ad2e899094e3f691a16ba1b137e9d9fa5682c06870f4e0`). The same archive is also in `/tmp/rust-vim-evidence-cache/`.

Follow-up. The fix that scans the `:edit +command` word before outer bars/comments changed the Ex parser definitions. The 9f11802 success remains historical evidence only. Both original 30-minute runs passed again in an independent copy of 91f1729. Regex ran for 1801 seconds, 6,902,799 executions, peak 670 MiB. Ex ran for 1801 seconds, 16,916,406 executions, peak 531 MiB. Both exited 0, produced 0 artifacts, and left the lock unchanged. The pre/post audit of 1150 source files, 2 runtimes, and helper found 0 differences. Hashes confirmed 0 missing or changed files in the original 42,531/25,735 corpus entries, and 857/2425 files were added to Root without overwriting existing entries. Final corpora reached 43,388/28,160. Actual target build fingerprints confirmed ASan/debug assertions, and those ELFs contained ASan/coverage symbols. Evidence is in [full verification of 91f1729](../target/verification/parser-fuzz-91f1729.tar.gz) (39,290,454 bytes, SHA256 `40d5dd04eb8c47acee56c1e6be189c32e7fe78238fc646e323852ca96e5f0150`) and the same cache. This pinned acceptance of 91f1729 does not cover later post-load execution changes.

Reverification on 2026-11-17. In an independent worktree at commit `cbd7b06`, which includes raw filename search and substitution syntax, we ran both sequentially with the original 30 minutes each, 16 KiB maximum, 10 seconds per input, 1024 MiB RSS, and fixed seed. Regex ran for 1801 seconds, 2,120,500 executions, peak 645 MiB. Ex ran for 1801 seconds, 54,600,477 executions, peak 577 MiB. Both exited 0, produced 0 artifacts, and left the lock unchanged. Checks of all hashes and attributes found 0 missing or changed entries across 1210 pinned source files and the initial corpora (regex 47,937/Ex 32,026 plus 34 filename patterns). We confirmed ASan symbols in both actual ELFs. Since the build fingerprint was absent in this checkout, we verified debug assertion settings from the absence of -O/--release in the actual command and the installed cargo-fuzz 0.13.2 configuration source, which we also saved. These checks distinguish binary inspection from configuration-source evidence.

We retained Root's existing corpora and added only 1824/1158 new files. Final corpora were 49,761/33,184. All source, actual runtimes, final corpora, initial/final audits, and results are in [full verification of cbd7b06](../target/verification/parser-fuzz-cbd7b06.tar.gz) (64,186,108 bytes, SHA256 `d8ffcc632cdbdba1ab273d75903ec73fcb21f90c1131382bb0a232f0738ad968`). We reread all 84,182 archive entries and confirmed hashes and attributes of 84,157 source/corpus/runtime entries matched the manifest. The same archive is in `/tmp/rust-vim-evidence-cache/`. Acceptance of subsequent I/O/readonly execution changes, latest full CI, and remote nightly runs is separate.

In local reverification on 2026-11-19, an independent checkout of pinned commit `a4ddea5` used the same input size, timeout, memory cap, and fixed seed as before. The Ex parser ran for 1801 seconds and 19,860,103 executions, with maximum RSS 576 MiB. The regex parser ran for 1801 seconds and 1,926,258 executions, with maximum RSS 577 MiB. Both exited 0, had no failure artifacts, and left the lock unchanged. We verified ASan and coverage symbols in the executables.

None of the 1382 pinned source files or 82,945 initial corpus entries went missing or changed. We merged 1318 Ex and 1091 regex entries without overwriting existing entries, reaching final corpora of 34,502 and 50,852. We reread and verified content and attributes for all 86,751 entries. The archive is 49,216,237 bytes with SHA-256 `62d7f8b0b2ef95fcf713a87ef0e9b0dd04235504adb6c8cd26740775f1f16dde`. [Local reverification evidence](../target/verification/parser-fuzz-a4ddea5.tar.gz)


Local reverification on 2026-11-26 used an isolated environment at pinned commit `0f98e37`, with the original fixed seed, 16 KiB limit, 10 seconds per input, RSS 1,024 MiB, and ASan.

| Target | Runtime | Executions | Peak RSS | Failure artifacts |
| --- | ---: | ---: | ---: | ---: |
| Ex | 1,801 seconds | 34,231,536 | 580 MiB | 0 |
| Regex | 1,801 seconds | 2,316,058 | 623 MiB | 0 |

Both exited 0. Hashes matched for 85,354 initial corpus entries, 1,455 source files, and the lockfile. Local result JSON and run logs are in the directory referenced by `/tmp/rust-vim-m3-final-fuzz-latest`.

Manual steps. Dispatch the GitHub Actions `Parser fuzzing` workflow manually and confirm both matrix jobs succeed; its nightly schedule was removed in `a73ee4a`, so a recurring nightly run needs the schedule to be restored first. Check the artifact's result.json for status=passed, returncode=0, fuzz_seconds>=1800, and lock_unchanged=true, and confirm that run.log and corpus/artifacts were saved. This work did not start an external workflow or push.

## M4 terminal character widths

- Manually verify character widths on major terminals

Substitute verification ran 4 `rv-view` rendering snapshots and 12 `rv-tui` differential rendering tests. When replacing a full-width character with a single-cell character, we compared every `vt100` cell for characters, full-width continuation cells, colors, reverse video, underline, and cursor position and visibility between full and differential rendering. We also verified screen restoration with `Ctrl-L` and `:redraw!` in a real terminal PTY containing full-width characters.

Manual steps

1. Open your usual terminal on Linux. Run the steps in an xterm-family terminal and another terminal implementation you use, recording the name, version, and font. Record the output of `stty -g` before launch.
2. Put `abc日本語`, the combining sequence U+0065 followed by U+0301, the ambiguous-width `·`, and the emoji `🙂` in a temporary UTF-8 file and open it with `rust-vim -u NONE filename`. Resize a narrow window so a full-width character wraps across the right edge.
3. Check the cursor position after `·` with `:set ambiwidth=single` and `:set ambiwidth=double`. In Normal mode, press `l` and confirm it does not stop on the second cell of a full-width character or inside a combining sequence.
4. Select a full-width character with `v` and replace it using `c`, `Z`, and Escape. Confirm that no old character or color remains in the second cell and that text and cursor match before and after `Ctrl-L` and `:redraw!`.
5. Exit with `:q!` and confirm cursor visibility, the alternate screen, and `stty -g` output return to their pre-launch states.
