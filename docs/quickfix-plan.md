# Quickfix: project-wide search and the compile–fix loop

Status: goal and completion criteria fixed on 2026-12-01 before implementation. Changes are recorded under "Revisions" with their reason.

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
