# Clarity and redundancy ledger

A record of the 2026-12-04 audit for ambiguity and unneeded redundancy. It is
a [record](README.md#records): the state column describes the end of that
audit.

## Scope

Audited: CI workflows and local verification scripts (`.github/`,
`scripts/*.sh`, the CI manifest), `README.md`, every file in `docs/`
(`progress.md` and `decisions.md` by search only), and the public API and
core types of every workspace crate. The Rust survey read each crate's public
surface and core modules in full and the rest by search for duplicated rules
and unreferenced items. It was not a line-by-line read of all 200k lines.

Not audited: `vendor/fancy-regex` (upstream code tracked by
`vendor/fancy-regex/RUST_VIM_PATCH.md`), test fixtures, the
`progress.md` (11,900 lines) and `decisions.md` logs line by line, and the ~545 Python
scripts beyond their entry points and shared helpers.

States: **verified** (fixed and checked), **kept** (needed, reason given),
**on hold** (needs a decision, an environment, or more tracing; not counted
as resolved).

## Development procedure and documentation

| # | Where | Problem | Resolution | State |
| --- | --- | --- | --- | --- |
| D1 | `docs/ci.md` | Said CI runs on pushes to `master`; `ci.yml` uses `main`. Did not mention the invariant check | States `main` and both CI steps, and that nothing else runs in hosted CI | verified |
| D2 | `.github/workflows/nightly.yml`, `fuzz.yml`; `design.md`, `performance.md`, `human-verification.md` | Workflows named "Nightly …" and docs giving 18:17/18:47 UTC schedules, although `a73ee4a` removed the schedules | Renamed to `performance.yml` / "Performance measurement" and "Parser fuzzing"; docs say manual dispatch; design table labelled as intended cadence with a pointer to `ci.md` | verified |
| D3 | `.gitignore`, `.dockerignore` | `.ci-cache` entries for a cache directory of the CI removed in `a73ee4a` | Removed | verified |
| D4 | `progress.md` "Current status", `README.md` Status | "336 items", "M0–M5 met" without the scope; M0 has an open CI exit item | Scope named (M0–M5 and pre-release); README points at the open hosted-CI items | verified |
| D5 | `human-verification.md` | CI steps asked for docker runs in the hosted workflow that no longer runs them; saved-byte control placed "at the start of ci.sh" | Steps describe what can verify each item now; control placed in `ci-build.sh` | verified |
| D6 | `implementation-checklist.md`, `everyday-vocabulary-plan.md` | Checklist said the corpus was compared only with Vim 9.1; the plan's open items record the 8.2.3995 run | Checklist item closed with links; plan sections say which reference each table used | verified |
| D7 | `README.md` `-i` | Called viminfo "the history file"; only `:oldfiles` entries are read and nothing is written | Describes what is read and that history is not kept | verified |
| D8 | `design.md`, `README.md` | `--features lsp`/`lua` described as opt-in (they are defaults); `RUST_VIM_LUA` missing from README; server value, empty value and startup failure unspecified | Defaults, the variables, empty values, `PATH` lookup, no arguments, failure at startup | verified |
| D9 | `docs/` | 40+ files with no statement of which are current and which are frozen records; `/tmp` and `target/` evidence links look like repository content | `docs/README.md` index; README links it | verified |
| D10 | `emacs-keys-plan.md` | "Status: plan … can be deleted" after the feature shipped | Status says implemented and which documents own the contract; file kept for rejected alternatives and open questions not repeated elsewhere | verified |
| D11 | `scripts/ci-build.sh` | Four example drivers used by the manifest were built only as a side effect of `cargo test` | Built explicitly with the others | verified |
| D12 | `docs/ci.md` | Twelve comparison scripts outside the manifest, unexplained | Listed with the entry point or record that runs each | verified |
| D13 | `pty-filter-footer.py`, `pty-read-file-report.py` | Called permanent in the log but run by nothing | Documented in `ci.md`; adding them to the manifest needs a run against pinned Vim 8.2.3995, which this environment lacks (only Vim 9.1) | on hold |
| D14 | `human-verification.md` M0/M1/M3 items, checklist | Items require hosted CI runs that build-only CI cannot provide | Documented; closing them needs an owner decision (hosted job or accepting the local Docker run) | on hold |
| D15 | Preflight snapshots, `modified-*` records | Several versions of one plan | Kept: each states its revision and is evidence for it; the index says the plan file is the later text | kept |
| D16 | `scripts/*.py` | `plain`, `fingerprint`, `normalized_rows`, `native_utf8` copied across 4–17 scripts | Not merged: each script is an independent comparison and is run standalone; merging needs every affected script rerun against pinned Vim | on hold |

## Code

| # | Where | Problem | Resolution | State |
| --- | --- | --- | --- | --- |
| C1 | `rv_core::Buffer::native_byte_column` | Returned `Option` but never `None`; callers read `None` as 0, as the storage column, or as a panic | Returns `usize` and documents the total contract; 60 call sites updated, test expectations unchanged in value | verified |
| C2 | `rv_core::{Snapshot,Line}::overlong_ascii_at` | Two implementations, no caller | Removed | verified |
| C3 | `rv-core/src/lib.rs` | Doc of `with_tracked_positions` attached to `set_journal_recording` | Moved | verified |
| C4 | `rv-core` `native_column`/`internal_column` | Same line-span lookup twice, double early return | `line_span_with_newline` helper | verified |
| C5 | `rv-core` `apply.rs`, `undo.rs` | "Mark survives line deletion" rule written 4 times, unset `"` guard 4 times; line-change accumulation twice | `survives_line_deletion`, `is_unset_last_position`, `LineChanges::merge_into` | verified |
| C6 | `rv_core::Pos`, `Snapshot/Buffer::line`, `byte_text`/`text_range` | Unit of `Pos.byte` (storage, not file bytes), LF inclusion, and the two meanings of `byte_text` undocumented | Documented | verified |
| C7 | `rv_core::Buffer::undo_position` vs `undo_sequence` | Two change numbers, names did not say which | Renamed to `applied_undo_sequence` (and the save field); both documented | verified |
| C8 | `rv_regex::Match` | `range` vs `groups[0]` vs `consumed` | Documented | verified |
| C9 | `rv-tui` `startup_read_*` | Five unused `&str` wrappers; flag `reading` hid that it picks "Interrupted" vs "[Permission Denied]" | Wrappers removed; flag renamed `read_started` and documented | verified |
| C10 | `rv-view` | `render_startup_buffer` unused; `scroll_substitute_confirmation_with_ambiwidth` only forwarded | Removed; the remaining default form documents its metrics | verified |
| C11 | `rust-vim` `journal.rs`, `fileio/recovery.rs` | FNV-1a written twice with swapped argument order | `fnv1a` module | verified |
| C12 | `rust-vim` `app.rs` startup | `HOME` read twice in one function | Reuses the first read | verified |
| C13 | `rust-vim::fileio::path_modifiers` | Shell for `~` came from `$SHELL`, not the editor options, undocumented; empty `$SHELL` became program `""` | Documented; empty value falls back to `/bin/sh` like `app.rs` | verified |
| C14 | `rust_vim::config::read_config`, `rv_script::Plugin::invoke` | Test-facing entry points that behave differently from the startup and hook paths | Documented the difference | verified |
| C15 | `rv-ex` mapping commands | Rule written in the parser and the executor | `CommandDef::is_mapping` | verified |
| C16 | `rv-ex` executor `ParseError` | Second type with the crate's public type name | Renamed `FileOptionError` | verified |
| C17 | `rv-ex` error strings | Parser and range errors matched by literal text in the executor | Shared constants | verified |
| C18 | `rv_ex::resolve_range(_with_current)` | Forwarding chain; parameter `last` meant line count while `ResolvedRange.last` is the range end; non-strict paths set `first` to the end | `_with_current` removed; `line_count`; documented | verified |
| C19 | `rv_ex::parse_next`, `parse_address` | Stricter than execution parsing, undocumented; one flag drove two rules | Documented; `execution` parameter | verified |
| C20 | `rv-engine` | 16 `pub` Editor methods and 3 re-exported functions with no reference anywhere | Removed | verified |
| C21 | `rv-engine` `set_line_mark`, Ex line APIs | Doc said column 0 (code uses first non-blank); 1-based APIs undocumented | Docs corrected | verified |
| C22 | `rv-engine` `defer_ex_after_save` | Copy of the 19-field `PendingEx` literal | Calls `defer_ex_after_request` | verified |
| C23 | `rv-engine` undo history | Three entry points repeating the same protocol | `go_to_history_destination` | verified |
| C24 | `rv-engine` `BelowMinimum::Default` | Variant never constructed | Removed; enum documented | verified |
| C25 | `rv-engine` `MotionResult.range`, `resolve_operator_motion`, `resolve_text_object` | `Range` not half-open; defaults ignore editor options | Documented | verified |
| C26 | `rv-core` undo `*_target` wrappers, `record_undo_save` | Used only by tests | Kept: they name a projection the tests check (destination or current sequence) | kept |
| C27 | `rv-ex` `CommandDef::accepts_bang` | Repeats names that group predicates also list | Kept: it mirrors Vim's per-command `EX_BANG` flag; group membership does not imply the flag | kept |
| C28 | `rv-ex` `range.rs` | Two range engines (`usize` and `i64`) with different overflow and error rules | Needs Vim observations of overflow cases before merging | on hold |
| C29 | `rv-ex` `dequote_ex_argument` vs `print::unquote` | Differ on Ctrl-V before `\|` | Needs a Vim observation to know which is right | on hold |
| C30 | `rv-ex` filename-argument lists, `++opt` skipping in completion | Hand-kept lists differ between parser and completion | Needs per-command Vim observation of completion | on hold |
| C31 | `rv-engine` `ExHandler` `&str` vs `_text` layers | Executor's two layers take messages differently | Needs tracing of every wrapper handler | on hold |
| C32 | `rv-engine` `modified` option | Stored in option maps although reads use the buffer state | Read paths not fully traced | on hold |
| C33 | `rust-vim` `quickfix.rs` `~` expansion | Two rules for unset `HOME` | Needs Vim observation | on hold |
| C34 | `rust-vim/examples` key tables | Copies of the modifier table in drivers | Kept: drivers are independent oracles for the differential scripts | kept |

## Rules adopted during the audit

- A survey candidate is a hypothesis. Each was rechecked against the code and
  callers before a change. Two early suspicions failed that check: the
  `tempfile` dependency is used outside tests, and a doc comment that looked
  misplaced belonged to the next function.
- "Unused" means no reference in `crates/`, `fuzz/`, `scripts/` and
  examples, and the crate is not published; then removal is safe in Rust.
- A behavioral difference between two copies is not merged until the
  reference Vim says which is right; it goes on hold instead.
- Lints are judged on the pinned toolchain (1.92.0): a newer Clippy reports
  `unnecessary_unwrap` in `rv-engine/src/loading.rs` that 1.92.0 does not.

## Follow-up 2026-12-05: Ex command attributes

The rows above keep their state at the end of the audit. This section
records later work on them.

- **C27** (`accepts_bang` repeating group names): resolved differently. The
  bang, range, line-range, `++opt`, `+cmd`, filename-argument, newline,
  filename-completion, `:silent` and raw-argument rules were separate lists
  of command names in the parser, address validation, completion and
  executor. Each `COMMANDS` row now declares them as `CommandFlags`
  (`7ea9706`), and the lists are gone. A temporary test compared all ten
  attributes for all 201 commands between the old lists and the flags and
  found them equal before the lists were removed.
- **Drift found by that change**: command-name completion appended a
  hand-kept list of the editor's own commands, which lacked `:lsphover`,
  `:lspdiagnostics`, `:lspdiagnext` and `:lspdiagprev`. Fixed by deriving the
  list from the table (`688e289`).
- **C30** (filename-argument lists differ between parser and completion):
  the difference is now explicit as `FILES` versus `XFILE`. Observed in
  pinned Vim 8.2.3995 that `:split`, `:vsplit`, `:tabnew`, `:new`, `:vnew`,
  `:xit`, `:exit`, `:update` and `:wqall` complete filenames (also after
  `++opt` and `+cmd`) and `:quit` and `:argdelete` do not; the nine commands
  were given `XFILE`, and completion skips `++opt`/`+cmd` by flag
  (`810d792`). Still open: Vim gives `:new` and `:vnew` `EX_CMDARG`, but the
  parser does not skip `+cmd` for them (execution rewrites them to
  `:split`/`:vsplit`, which do), so a `|` inside their `+cmd` ends the
  command early. Needs a Vim observation of that case before changing.
- **Remaining structure**: `Executor::execute_resolved_with_messages` is one
  function of about 2,000 lines that dispatches by command name in sequence.
  The attribute gates before dispatch now read flags, but the handlers still
  share its local state.
