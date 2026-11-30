# LSP feedback loop: diagnostics and definition navigation

Status: complete on 2026-11-30 (see Results). The goal and completion criteria below were fixed before implementation; the only correction is recorded under Results.

## Wall

rust-vim reached M0–M5 with Vim-compatible editing verified against pinned Vim, but its language-server integration supported only the explicit `:lsphover` command.

- Limit: with `RUST_VIM_LSP_SERVER=rust-analyzer`, a user editing Rust saw no compiler errors or warnings and could not jump to a definition. The basic code-editing loop (edit → see the problem → navigate to the related code → come back) needed another editor.
- Cause: `rv-lsp::Client::receive` dropped every server notification, including `textDocument/publishDiagnostics`; the only request it could issue was `textDocument/hover`; `rv-core::LspMessage` and `LspRequest` had no diagnostic or location types; `rv-view` had no style for diagnostics; the engine had no command that turns a server location into a cursor or buffer change.

Other candidates considered: blockwise Visual (`Ctrl-V`) is excluded by a recorded user decision; CI was deliberately reduced to a build check by the owner in `a73ee4a`; viminfo write-back and more tree-sitter grammars have smaller value than making the existing LSP extension usable for everyday code editing.

## Goal

With the `lsp` feature and a real language server, rust-vim shows the server's diagnostics on screen while text is edited, lets the user list and step through them, and jumps to a symbol's definition in the same or another file with the jump list able to return.

## Completion criteria

1. **Diagnostics appear**: in a real PTY session with rust-analyzer on a temporary Cargo project, a file containing a type error shows the error range with a diagnostic style, and `:lspdiagnostics` lists it with 1-based line, column, severity, and the server's message.
2. **Diagnostics follow and refresh**: inserting lines above a diagnostic keeps its highlight on the same text until the server republishes; fixing the error and saving removes it (no highlight, `:lspdiagnostics` reports none).
3. **Stepping**: `:lspdiagnext` / `:lspdiagprev` move the cursor to the next / previous diagnostic start (wrapping like `wrapscan`) and show its message.
4. **Definition**: `:lspdefinition` on a call whose definition is in another file of the project opens that file with the cursor on the definition; `Ctrl-O` returns to the call site. A same-file definition moves the cursor and records a jump.
5. **Encoding correctness**: diagnostic and definition positions on lines with Japanese text are correct for both UTF-8 and UTF-16 position encodings (unit tests with a scripted server, plus the real server for UTF-8).
6. **Stale safety**: a publication for an older document version is mapped to the current text through the recorded line changes, or dropped when it cannot be mapped; it is never drawn at unmapped positions. Diagnostics on changed lines are dropped until the server republishes.

## Preserved conditions

- Builds with and without `lsp`; the default build has no new dependency.
- `cargo fmt --check`, Clippy with all features and targets `-D warnings`, and the full Rust test suite pass, apart from failures proven to exist before this change.
- No change to editing behavior without an LSP server (differential behavior against Vim is unchanged because diagnostics exist only when a server publishes them).
- Rendering cost per frame with diagnostics stays proportional to the visible rows.

## Findings that shaped the design

Observed with rust-analyzer 1.97.0 (`scripts/pty-lsp-rust-analyzer.py` and a raw JSON-RPC probe):

- It accepts the UTF-8 position encoding.
- It does not republish diagnostics after `didChange` (nothing within 35 seconds), so diagnostics must move with the text.
- It publishes `cargo check` results, which describe the file on disk, under the current document version, including after edits that moved lines.
- After `didClose` it republishes the file's diagnostics from disk without a version. The first implementation closed every document except the active one, so a definition jump and `Ctrl-O` applied disk positions to an unsaved buffer. Documents now stay open while their buffer is loaded.
- `cargo check` runs again only after `didSave`, which the editor did not send before.

The resulting rules are in [decisions](decisions.md#2026-11-30-lsp-documents-follow-loaded-buffers) and the design's LSP section.

## Results

| Criterion | Evidence |
| --- | --- |
| 1 | `scripts/pty-lsp-rust-analyzer.py`: the cells of `"日本"` are underlined, `u32` is not part of the error, and `:lspdiagnostics` lists `4:19 error: mismatched types` |
| 2 | Same script: after `ggO// one<CR>// two<Esc>` the underline is on row 5 and not row 3, and still there after 8 more seconds of server traffic; after `c4l1<Esc>:w` `:lspdiagnostics` reports `LSP: 診断はありません` and nothing is underlined. Unit tests: `diagnostics_follow_inserted_lines_and_drop_on_edited_lines`, `a_whole_buffer_save_is_reported_to_the_server`, `re_sent_diagnostics_point_back_to_their_first_version_until_saved` |
| 3 | Same script (`(1/3)` on row 5, `:lspdiagprev` wraps to `(3/3)`); `diagnostics_are_listed_and_stepped_through_with_wrapscan` also checks `nowrapscan` |
| 4 | Same script: E37 from a modified buffer without `hidden`; with `hidden`, `util.rs` opens on `helper` at column 7 and `Ctrl-O` returns to the call. Unit tests for same-file jumps, UTF-16 columns resolved after loading, and stale replies |
| 5 | `utf16_diagnostics_decode_japanese_columns_and_clamp_to_the_text`, `a_same_file_definition_moves_the_cursor_and_records_a_jump` (UTF-16 column 20 → byte 24 after `日本`), `another_file_definition_loads_it_and_ctrl_o_returns`; the real server ran with UTF-8 on a line containing `日本` |
| 6 | `a_late_publication_is_carried_from_its_version_or_ignored`, `an_earlier_position_is_preferred_only_while_it_can_be_carried`, `results_that_only_fit_the_saved_text_point_back_to_it`, `anchor_changes_accumulate_line_edits_independently_of_rendering`; `search_matches_are_painted_over_diagnostics_and_edits_move_them` checks that nothing is drawn between an edit and the next refresh |

Preserved conditions: `cargo test --workspace --all-features --locked` passed 3,062 tests with 0 failures or ignored tests (3,040 before the change, all passing). Formatting and Clippy with all features and targets passed on the pinned 1.92.0 toolchain (the local 1.97 Clippy also reports `unnecessary_unwrap` in the untouched `loading.rs`). The default build has no `lsp-types` dependency. In a release measurement with 200,000 lines and 10,000 diagnostics, the slowest of 50 edits plus `refresh_lsp` took 0.95 ms and the slowest render 0.94 ms (0.86 ms without diagnostics). An earlier version that kept byte offsets took 12.1 ms per edit, so diagnostic ranges are kept in line and byte coordinates and are only renumbered when lines move.

Criterion correction: with the original fixture `let x: u32 = "日本";`, fixing the type error makes rustc report the now-unused `x`, so "reports none" was false for reasons unrelated to the editor. The fixture binds `_x` instead, and the criterion is checked as written.

Known limit: a `cargo check` position that is stale but also fits the edited text (for example after inserting lines above it before the first check finishes) is shown where rust-analyzer put it until the next save. Diagnostics are not adjusted within an edited line; they disappear until the next publication.

The end-to-end script is not part of `scripts/ci.sh` because the pinned CI image has no rust-analyzer and CI currently builds only.
