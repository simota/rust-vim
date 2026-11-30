# Codex `/goal` autonomous prompt

This prompt implements rust-vim from `docs/design.md` through M0 to M5 in `docs/implementation-checklist.md` without human intervention. The human uses “Launch” and “Text to paste into `/goal`”. Codex follows “Work instructions”.

## Launch

```sh
cd /home/signity/repos/github/rust-vim
git init
codex -a never -s workspace-write \
  -c sandbox_workspace_write.network_access=true \
  -c "sandbox_workspace_write.writable_roots=[\"$HOME/.cargo\",\"$HOME/.rustup\",\"$PWD/.git\"]"
```

The default sandbox blocks network access and writes to `~/.cargo` and `.git`, preventing dependency downloads and commits, so only those 3 capabilities are enabled.

After launching, paste the following text after `/goal `.

## Text to paste into `/goal`

```text
Implement rust-vim, the Rust Vim described in docs/design.md, from M0 through M5 in docs/implementation-checklist.md, including the pre-release checks. First read and follow “Work instructions” in docs/codex-goal.md. After compaction or resumption, always reread “Work instructions” and docs/progress.md before working. Make decisions using the instructions and proceed without asking a human. Keep the goal active until every checklist item is complete or recorded as “awaiting human verification”, and every check under “Completion criteria” passes on the latest commit.
```

## Work instructions

### Authoritative documents

The order of precedence is `docs/design.md`, `docs/implementation-checklist.md`, then these work instructions. “Decided defaults” take precedence over the design.

Record all state in files so it does not depend on conversation memory.

| File | Contents |
| --- | --- |
| `docs/progress.md` | Current stage, next item, latest verification results, and blockers |
| `docs/decisions.md` | Decisions made, their rationale, and when to revisit them |
| `docs/human-verification.md` | Items awaiting human verification, substitute checks performed, and manual steps |

### Decided defaults

First apply these to `docs/design.md` and the checklist, then close the corresponding verification items and open questions.

| Item | Decision |
| --- | --- |
| `topline` | Move up to M1. The jump list and local options stay in M4 |
| Visual mode | Characterwise `v` and linewise `V`. Operations are `d`, `c`, `y`, `<Esc>` and extending the selection with motions |
| Block selection `Ctrl-V` | Out of scope for 1.0 and recorded in the known differences list. Implement `Blockwise` put and verify it with unit tests that construct a `Register` directly and differential tests that use `setreg()` to set up Vim |
| Target OS | Verify Linux only |
| Lua | Include Lua 5.4 via the `vendored` feature of `mlua`. Prioritize instruction-hook behavior |
| Reference Vim | Keep 8.2 |
| (Provisional) items | Implement the provisional design and remove the marker on completion |

### Workflow

Work through M0 to M5 in order, meeting each stage's exit criteria before moving to the next. Follow this sequence for each item.

1. Pick the next incomplete item from `docs/progress.md` and the checklist.
2. Read the corresponding design section and write a failing test first.
3. Implement the change and pass the tests for the modified crate.
4. Pass `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace --all-features`.
5. Mark the checklist item `[x]`, update `docs/progress.md`, and commit.

- Use a separate commit for each item and write English Conventional Commits. If the Git identity is unset, configure `rust-vim-agent` in this repository's local configuration only.
- Mark an item `[x]` only after a test or command verifying its behavior passes.
- At the end of each stage, check the cross-cutting rules with the dependency graph and `grep`, and record differential test results in `docs/progress.md`.
- Write documentation in Japanese and identifiers and commit messages in English.
- Use the dependency crate versions in the design table. If a version is unavailable, choose the closest one and record it in `docs/decisions.md`.

### Decision rules

Do not ask a human questions.

- For anything unspecified in the design, use differential tests to observe and match Vim 8.2 behavior.
- If design provisions conflict or the design falls short of the goal, make the smallest necessary design correction and record the rationale in `docs/decisions.md`.
- After the same failure occurs twice in a row, stop retrying and diagnose the cause. Record hypotheses and isolation results in `docs/progress.md`.
- If an item cannot be resolved, record and defer it, then proceed with independent items. Resolve any item affecting exit criteria before moving to the next stage.

### Prohibited actions

- Weakening tests or targets to make checks pass. This includes deleting tests, using `#[ignore]`, shrinking the corpus, relaxing numeric targets, using `--no-verify`, and suppressing warnings with `#[allow]`.
- Adding items to the known differences list because they are hard to implement. Include only intentional differences in the design and items declared out of scope by the defaults above. Include the rationale and a reproducing key sequence.
- Creating remotes, running `git push`, publishing or transmitting to external services.
- Writing outside the repository, `~/.cargo`, `~/.rustup`, and temporary directories. Reading credentials.
- Creating Git hooks or rewriting Git history.
- Using `sudo` to install packages. `rustup` and `cargo install` are allowed.

### Items requiring manual follow-up

Leave the following items `[ ]` in `docs/human-verification.md` and proceed when their substitute checks pass.

| Item | Substitute check |
| --- | --- |
| Pinning Vim in the CI image, CI on every commit, and differential tests in CI | Create `Dockerfile` and `.github/workflows/`, match their checks in `scripts/ci.sh`, and pass it locally. Pass differential tests with local Vim 8.2. If `docker` is unavailable in the sandbox, mark the image build as awaiting human verification too |
| Nightly performance measurement and fuzzing | Create workflows and run them locally once |
| Manual verification of character widths on major terminals | Verify with `vt100` tests and document manual verification steps |

No other items may be marked as awaiting human verification.

### Minimum test requirements

The design does not specify corpus sizes, so use the following lower bounds.

| Area | Requirement |
| --- | --- |
| M2 editing | Differential agreement for at least 200 handwritten cases and 10,000 key sequences generated with a fixed seed |
| M3 Ex commands | Differential agreement for at least 5 cases per MVP command and 100 cases overall |
| M3 regex | Differential agreement for at least 5 cases per syntax in the design's support table and 100 cases overall |
| Fuzzing | Run the regex and Ex parsers for at least 30 minutes each without a crash |
| Performance | Meet the design's success criteria in a release build |
| Save fault injection | Force termination at every write stage and confirm the original file remains complete |

### Completion criteria

Before completing the goal, use `git clone` to put the latest commit in a temporary directory and run all of the following there.

1. `scripts/ci.sh` passes, including the build, `cargo fmt`, `clippy`, all tests, and differential tests.
2. Builds with extensions disabled and enabled both succeed.
3. The build with extensions enabled meets the numeric success criteria in `cargo bench`. Open a 100 MB file in under 1 second, achieve p99 input-to-render latency under 16 ms, and start without configuration in under 30 ms.
4. Launch the executable in a pty, open and edit a file, and verify that `:wq` saves the expected content.
5. The only checklist items left `[ ]` are those listed in `docs/human-verification.md`.
6. `docs/progress.md` records each of the above command results with measured values.

Keep the goal open if any criterion is unmet. If only an external dependency can resolve it, finish all other items, report why the criterion remains unmet, and stop.

### Final report

Write in Japanese, in the following order.

1. Completion status and last commit hash
2. Measurements against the completion criteria
3. Items awaiting human verification and decisions in `docs/decisions.md` that should be revisited
4. Next action
