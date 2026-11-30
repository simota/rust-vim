# Everyday command vocabulary

Status: in progress. The goal and completion criteria below were fixed on 2026-11-30 before implementation. Changes are recorded under "Revisions" with their reason.

## Wall

The project goal is that "everyday Normal, Insert, Visual, and Ex operations produce the same results as Vim". M0–M5 verified the commands in the design's stage table to a very high standard, but that table covered only a small subset of what Vim users type every minute. Typing the following into rust-vim on 2026-11-30 (`39f1553`) did nothing, did something else, or reported E518, while Vim edited the text:

| Area | Missing (observed in a PTY against the same input in Vim) |
| --- | --- |
| Motions | `f` `F` `t` `T` `;` `,`, `E` `ge` `gE`, `%`, `*` `#`, `H` `M` `L`, `{` `}` |
| Scrolling | `Ctrl-F` `Ctrl-B` `Ctrl-E` `Ctrl-Y` `zz` `zt` `zb` (the example `init.vim` maps `Ctrl-F` to `Ctrl-D Ctrl-D` as a workaround) |
| Operators and commands | `>` `<` (`>>` `<<`), `Ctrl-A` `Ctrl-X`, `gv`, `gi`, `R` |
| Visual mode | `o`, `>` `<`, `J`, `~` `U`, `r`, `p` `P` |
| Text objects | `iW` `aW`, `i'` `a'` `` i` `` `` a` ``, `i[` `a[`, `i{` `a{` (`iB` `aB`), `i<` `a<`, `ip` `ap` |
| Insert mode | `Ctrl-W` `Ctrl-U` `Ctrl-R {reg}` `Ctrl-O {cmd}` `Ctrl-T` `Ctrl-D` `Ctrl-N` `Ctrl-P`; `autoindent` is an unknown option |

- Limit: a Vim user cannot edit code in rust-vim without constantly hitting missing commands; even moving to a character on the line (`f`), jumping to a matching bracket (`%`), indenting (`>>`), paging (`Ctrl-F`), changing inside braces (`ci{`), deleting a typed word (`Ctrl-W`), keeping indentation on a new line (`autoindent`) and completing a word (`Ctrl-N`) are unavailable. The LSP and syntax extensions are of limited use while basic editing is not possible.
- Cause: the parser (`rv-engine/src/parser.rs`) only recognizes the keys in the design's M1/M2 stage table; `Motion`, `Operator` and `TextObject` have no variants for the rest; Insert mode (`insert.rs`) ignores every control key except Backspace, Tab, Enter and `Ctrl-V`; the option table has no `autoindent`, `shiftround`, `softtabstop`, `smarttab` or `nrformats`; the view has no Insert completion menu.

Other candidates considered: CI that runs only a build (an explicit owner decision in `a73ee4a`), blockwise Visual (excluded by a recorded user decision), LSP completion (it needs Insert completion, which this goal adds), and more tree-sitter grammars or viminfo write-back (smaller value than making everyday editing possible).

## Goal

With the commands in the table above, rust-vim edits text, moves the cursor, fills registers and marks, and repeats with `.` the same way as Vim, so that an ordinary Vim editing session on source code works without reaching for another editor.

## Completion criteria

1. **Vocabulary works and matches Vim**: every command in the "Wall" table is accepted in the modes where Vim accepts it (Normal, after an operator where it is a motion or text object, Visual), with counts, and produces the same text, cursor, registers and marks as the reference Vim in a differential corpus (`scripts/differential-everyday.py`) with at least 5 cases per command, including multibyte (Japanese) text, line boundaries and failure cases (target not found).
2. **Repeat and undo**: changes made with `>`, `<`, `Ctrl-A`, `Ctrl-X`, `R`, Visual `>`/`<`/`J`/`~`/`U`/`r`/`p`, text-object operators and Insert keys are repeated by `.` and undone by one `u` as in Vim; the corpus checks `.` and `u` for each.
3. **Options**: `autoindent` (`ai`), `shiftround` (`sr`), `softtabstop` (`sts`), `smarttab` (`sta`) and `nrformats` (`nf`) are accepted by `:set` and in the configuration file, and the corpus shows their effect on `o`, `O`, Enter, `>>`, `<<`, `Ctrl-T`, `Ctrl-D`, Tab, Backspace and `Ctrl-A`.
4. **Scrolling**: `Ctrl-F`, `Ctrl-B`, `Ctrl-E`, `Ctrl-Y`, `zz`, `zt`, `zb`, `z<CR>`, `z.`, `z-` move the view and cursor like Vim in an 80×24 real-terminal comparison (top line and cursor row).
5. **Insert completion**: `Ctrl-N`/`Ctrl-P` complete keywords from the current buffer (and other loaded buffers) in Vim's order, cycle through matches back to the original text, and a candidate menu is visible on screen in a real terminal while more than one match exists; the corpus compares the resulting text.
6. **Real use**: a scripted PTY session (`scripts/pty-everyday.py`) edits a Rust source file using these commands and saves the expected bytes.

## Preserved conditions

- `cargo fmt --all --check`, Clippy with all features and targets `-D warnings`, and `cargo test --workspace --all-features --locked` pass, apart from failures proven to exist before this change.
- Existing differential behavior is unchanged: commands that worked before keep their results (checked by the existing Rust tests and a sample of existing differential scripts).
- No new dependency in the default build.
- Input-to-render latency stays within the design target (p99 < 16 ms on a 100 MB file) for the new motions; searches that scan the buffer (`*`, `%`, completion) are bounded by the existing search machinery.

## Unverified assumptions

- The reference is pinned Vim 8.2.3995. It could not be built in this environment (building it was refused), so differential runs use the system Vim 9.1 (`vim -u NONE -N`) with the same harness. Vim 9.1 is known to differ from 8.2 in some text-object cases (for example `va(i(d`). Every new case is run against 9.1; where the documented 8.2 behavior is known to differ, the 8.2 behavior is followed and the case is recorded. A run against pinned 8.2 (the Docker image) is still required before calling the corpus "matching pinned Vim".

## Not in this goal

`=` (needs C/Lisp indenting), `gq` formatting, sentence motions and objects (`(`, `)`, `is`, `as`), tag objects (`it`, `at`), `smartindent`/`cindent`, blockwise Visual and completion sources other than keywords (`Ctrl-X` submodes). These are less frequent in everyday editing than the commands above and are left for later goals; they are not claimed as done.

## Revisions

None yet.
