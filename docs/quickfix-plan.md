# Quickfix: project-wide search and the compile–fix loop

Status: implemented and verified against the system Vim 9.1 on 2026-12-01 (see Results). The goal and completion criteria were fixed before implementation; open items are listed below. Changes are recorded under "Revisions" with their reason.

## Wall

rust-vim edits one file at a time very faithfully, but it has no way to work across a project. On 2026-12-01 (`08d6c9a`) the following all answer `E492: Not an editor command` (the names are only known to the command-name completion table):

| Area | Missing |
| --- | --- |
| Running tools | `:make`, `:grep` (and their `!` forms) |
| Reading results | `:cfile`, `:cgetfile`, `:cbuffer`, `:cgetbuffer` |
| Navigating | `:cc`, `:cnext`, `:cprevious`/`:cNext`, `:cfirst`/`:crewind`, `:clast`, `:cnfile`, `:cpfile`, `:clist` |
| Quickfix window | `:copen`, `:cclose`, `:cwindow` |
| Options | `makeprg`, `grepprg`, `errorformat`, `grepformat`, `shellpipe` are unknown options (E518) |

- Limit: a Vim user cannot find every use of a name across files, or step through the errors a compiler or test run reports. The only cross-file jump is `:lspdefinition`, and LSP diagnostics cover only the current buffer and need a server. The edit–compile–fix loop, which is the reason many people use Vim as a programming editor, has to leave the editor.
- Cause: the engine has no list of locations and no `errorformat` parser; the Ex executor has no commands that run a program and keep its output; the option table has none of the options above; windows can only show file buffers.

Other candidates considered:

| Candidate | Why not now |
| --- | --- |
| Blockwise Visual (`Ctrl-V`) | Excluded by a recorded user decision ([known differences](known-differences.md)). |
| Folding, `gq`, `=`, sentence objects | Useful inside one file; none of them opens up a workflow that is impossible today. |
| More LSP requests (references, rename) | References need a list of locations to show; this goal provides it. |
| `:vimgrep`, location lists | Built on the same list and navigation; follow-ups once the quickfix list exists. |

## Goal

From inside rust-vim, a user runs `:grep` or `:make`, the output is turned into a list of locations with Vim's `errorformat` rules, and they move through the list (`:cn`, `:cp`, `:cc`, `:clist`, the quickfix window) to the right file, line and column, the same way as in Vim.

## Completion criteria

1. **errorformat parsing matches Vim**: for a corpus (`scripts/differential-errorformat.py`) of at least 300 (format, input) pairs covering `%f %l %c %v %t %n %m %r %p %s %*{conv} %[...] %%`, the `%-`/`%+` prefixes, multi-line formats (`%E %W %I %N %A %C %Z`), `%G`, file-stack and directory-stack formats (`%P %Q %O %D %X`), Vim's default `errorformat` and `grepformat`, and outputs of real tools (`grep -n`, `gcc`-style, `rustc`/`cargo` with a user errorformat, `make` entering/leaving directories), rust-vim's list has the same entries as Vim's `getqflist()`: file name, line, column, virtual-column flag, type, number, text, pattern and validity.
2. **Navigation matches Vim**: `:cc [N]`, `:cnext`, `:cprevious`, `:cNext`, `:cfirst`, `:crewind`, `:clast`, `:cnfile`, `:cpfile` with counts and `!` move to the same buffer, line and column and print the same `(N of M): text` message as Vim; at the ends they give the same errors (`E553`, `E42`); with an unsaved buffer they give `E37` unless `hidden`/`autowrite`/`!` applies; `Ctrl-O` returns to where the jump started. `:clist` and `:clist!` (and with a range) print the same lines. Compared against Vim in a real terminal (screen text and cursor) for at least 60 command sequences (`scripts/pty-quickfix.py`).
3. **Tools run as in Vim**: `:make [args]` and `:grep [args]` run `makeprg`/`grepprg` (`$*` replaced by the arguments, `%` and `#` expanded) through the shell with `shellpipe` into a temporary file, show the output in the terminal like `:!`, read the result with `errorformat`/`grepformat`, and jump to the first entry; the `!` forms do not jump. `autowrite` writes the buffer before `:make`. `:cfile`, `:cgetfile`, `:cbuffer` and `:cgetbuffer` build lists from a file or buffer. Checked against Vim in a real terminal.
4. **Quickfix window**: `:copen [height]`, `:cwindow` and `:cclose` open and close a window below the others showing one line per entry in Vim's `file|line col N| text` form; `<CR>` on a line jumps to that entry in the window above; the current entry is followed by `:cn`/`:cp`. Screen contents compared with Vim in a real terminal.
5. **Real use**: a scripted PTY session edits a small project: `:grep` a name used in three files, step through the matches and change them, run `:make` with a Makefile whose compiler step reports errors in two files, fix them from the list, rerun `:make` until it reports nothing, and save. Saved bytes equal Vim's for the same keys.
6. **Options**: `makeprg` (`mp`), `grepprg` (`gp`), `errorformat` (`efm`), `grepformat` (`gfm`), `shellpipe` (`sp`) are accepted by `:set`, `:set {opt}?`, `:set {opt}&` and the configuration file, with Vim's Unix defaults; `makeprg`/`grepprg`/`errorformat` are global-local like in Vim.

## Preserved conditions

- `cargo fmt --all --check`, Clippy with all features and targets `-D warnings`, and `cargo test --workspace --all-features --locked` pass, apart from failures proven to exist before this change.
- Existing behavior is unchanged: `:!`, buffer switching, the jump list and the option listing keep their results (existing Rust tests; existing option-default tests are only extended with the new options).
- The engine stays free of I/O: running programs and reading files go through `Effect`/`Event`.
- No new dependency.

## Unverified assumptions

- The reference is pinned Vim 8.2.3995, which cannot be built here (same as the [everyday vocabulary](everyday-vocabulary-plan.md#unverified-assumptions) goal). Comparisons use the system Vim 9.1. Quickfix behavior relevant here changed little between 8.2 and 9.1; where a known 9.x-only feature appears (for example `%e`/`%k` end positions, `%>`, `quickfixtextfunc`), it is left out and not claimed.
- The error-format engine reuses rv-regex for the regular expression Vim builds from each format; the assumption that rv-regex accepts every construct Vim generates is checked by the corpus.

## Not in this goal

Location lists (`:lgrep`, `:lnext`, ...), `:vimgrep`, `:cexpr`/`:caddexpr` (VimL), `:colder`/`:cnewer` list history, `:cdo`/`:cfdo`, `:chistory`, `quickfixtextfunc`, `QuickFixCmdPre`/`Post` autocommands, and `makeencoding`. They are follow-ups and are not claimed as done.

## Results

Reference for all comparisons: the system Vim 9.1 (`vim -u NONE -N`), see "Unverified assumptions".

| Criterion | Evidence |
| --- | --- |
| 1 errorformat | `scripts/differential-errorformat.py`: 341 of 341 (format, input) cases give the same entries as Vim's `getqflist()` (file name, line, end line, column, end column, virtual-column flag, pattern, module, number, type, text, validity) or the same error number. They cover every conversion, `%-`/`%+`, `%E %W %I %N %A %C %Z %G`, `%P %Q %O %D %X` with real directories, Vim's default `errorformat` and `grepformat`, invalid formats (E372–E378), case-insensitive matching, order-dependent pairs of 12 formats, and outputs of `grep -n`, gcc, make with nested directories, Python, tsc, go and real `cargo build` output (short and long forms). A negative control (upper-casing `%t`) makes 13 cases fail. `crates/rv-engine/tests/errorformat.rs` and `crates/rv-regex/tests/filename_class.rs` keep cases captured from Vim as Rust tests. |
| 2 Navigation | `scripts/pty-quickfix.py`: 92 of 92 command sequences give the same screen text and cursor after every step as Vim in an 80×24 terminal, and the same saved files. 37 of them are navigation and listing sequences (`:cc` with numbers, counts, `0` and too-large values, `:cnext`/`:cprevious`/`:cNext` with counts and at both ends, `:cfirst`, `:crewind N`, `:clast N`, `:cnfile`, `:cpfile`, `:cNfile`, abbreviations, invalid and missing-file entries, `Ctrl-O`, `:clist`, `:clist!`, `:clist 2,4`, `:clist -2,`, `:clist +2`); 5 cover unsaved changes (E37, a jump in the same file, `!` discarding the change, 'hidden', 'autowrite'). `crates/rv-ex/tests/quickfix.rs` checks the same navigation, listing and `!` behavior with values recorded from Vim. |
| 3 Tools | The same script runs `:make`, `:make!`, `:make args`, `:make` with `$*` and `%` in 'makeprg', with autowrite, with a nonzero exit and with a list without valid entries, `:grep`, `:grep!`, `:grep pattern %`, a grep without matches, a custom 'grepprg', and `|` after both commands (including Vim's `$*`-swallows-the-bar behavior), plus `:cfile`, `:cgetfile`, `:cbuffer`, `:cgetbuffer` with a range, a missing file (E40) and an empty list (E42). |
| 4 Window | 19 sequences compare `:copen`, `:copen 3`, `:copen` when open, reopening (with its file message), `:cclose`, `:cwindow` opening, staying closed and closing, `<CR>` on valid, invalid and other-file lines, `:cnext` inside and outside the window (the window follows and no message is printed), a new list while the window is open, `x` in the window (E21), `:q` in the window, `:make` then `:copen`, and `:grep` then `:cwindow` and `<CR>`. |
| 5 Real use | `scripts/pty-quickfix-session.py` renames a variable in four files by stepping through `:grep -w` matches with `:s` and `:update`, lists the matches, runs `:make` whose step reports errors in two files, fixes them with `dd` and `f;lD`, opens the window, runs `:make` again until it reports nothing and closes the window. The saved files equal Vim's, the rename and fixes are complete, and 30 of the 31 screens are equal; the remaining one is listed under "Open items". |
| 6 Options | `:set {opt}?`, `:set {opt}&`, `:set` with escapes, values from a configuration file (`-u init.vim`, case `config-options`), command-line completion of all five defaults (compared with Vim's `<Tab>` completion text), and `:setlocal`/`:setglobal`/`:set`/`:set {opt}<` for 'makeprg' (Rust test with values recorded from Vim, PTY case `setlocal-makeprg`) behave like Vim. A buffer's local 'errorformat' is the one `:cbuffer` uses. |

Preserved conditions: `cargo +1.92.0 test --workspace --all-features --locked --no-fail-fast` passes all 3,167 tests (0 failed, 0 ignored; 3,113 before this work). Formatting and Clippy with all features and targets pass on the pinned 1.92.0 toolchain. No dependency was added. One existing test, the list of option defaults for command-line completion, gained the five new options and 'errorfile'. Reading an error list takes about 40 ms in a release build for Vim's default 'errorformat' (compiling its 25 patterns; 380 ms in a debug build).

## Open items

- Screen differences found on the way that are not caused by quickfix and exist for other commands too (each reproduced with existing commands): rust-vim omits the `:{command}` echo line above the listings of `:ls`, `:marks` and `:jumps` (fixed here for `:clist` only); when a command is typed at a hit-enter prompt (for example `:bogus` after `:clist`), rust-vim redraws before showing its error while Vim keeps scrolling; after a command that deletes or inserts window lines (`dd`), Vim clears the message line and rust-vim keeps it (also for `"file" written`). The cases in `scripts/pty-quickfix.py` dismiss prompts with Enter before the next command; the real-use session shows the third difference once.
- The current entry in `:clist` and the quickfix window is highlighted in Vim; the comparisons check text and cursor only.
- Not compared against pinned Vim 8.2.3995 (see "Unverified assumptions").
- Error files are decoded as UTF-8 (invalid bytes replaced); 'makeencoding' is not supported.
- `:cdo` and `:cfdo` were added after this milestone. They run Ex commands at valid results or in the listed files. In a multi-file batch with `:update`, rust-vim shows the latest write report. Vim can accumulate reports and prompt for Enter. The `batch-entries`, `batch-files`, and `filter-batch` PTY cases compare the screens and saved files with `:silent`.
- Quickfix list history, `:vimgrep`, and `:vimgrepadd` were added after this milestone. See [Searching a project and fixing build errors](../README.md#searching-a-project-and-fixing-build-errors) for usage. Location lists, fuzzy vimgrep matching, and `grepprg=internal` remain open.

## Revisions

None. The criteria above are the ones fixed before implementation.
