# Everyday command vocabulary

Status: implemented and verified against the system Vim 9.1 on 2026-12-01 (see Results); one criterion detail and the run against pinned 8.2 remain open (see "Open items"). The goal and completion criteria below were fixed on 2026-11-30 before implementation. Changes are recorded under "Revisions" with their reason.

## Wall

The project goal is that "everyday Normal, Insert, Visual, and Ex operations produce the same results as Vim". M0–M5 verified the commands in the design's stage table to a very high standard, but that table covered only a small subset of what Vim users type every minute. Typing the following into rust-vim on 2026-11-30 (`39f1553`) did nothing, did something else, or reported E518, while Vim edited the text:

| Area | Missing (observed in a PTY against the same input in Vim) |
| --- | --- |
| Motions | `f` `F` `t` `T` `;` `,`, `E` `ge` `gE`, `%`, `*` `#`, `H` `M` `L`, `{` `}` |
| Scrolling | `Ctrl-F` `Ctrl-B` `Ctrl-E` `Ctrl-Y` `zz` `zt` `zb` |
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

- The reference is pinned Vim 8.2.3995. It could not be built in this environment (building it was refused), so differential runs use the system Vim 9.1 (`vim -u NONE -N`) with the same harness. Vim 9.1 is known to differ from 8.2 in some text-object cases (for example `va(i(d`). Every new case is run against 9.1; where the documented 8.2 behavior is known to differ, the 8.2 behavior is followed and the case is recorded. A run against pinned 8.2 (the Docker image) was required before calling the corpus "matching pinned Vim"; that run was done on 2026-12-01 (see "Open items").

## Not in this goal

`=` (needs C/Lisp indenting), `gq` formatting, sentence motions and objects (`(`, `)`, `is`, `as`), tag objects (`it`, `at`), `smartindent`/`cindent`, blockwise Visual and completion sources other than keywords (`Ctrl-X` submodes). These are less frequent in everyday editing than the commands above and are left for later goals; they are not claimed as done.

## Results

Reference for the comparisons in this table: the system Vim 9.1 (`vim -u NONE -N`, `backspace=indent,eol,start`), see "Unverified assumptions". The later run against pinned Vim 8.2.3995, which matches all 7,686 cases, is recorded under "Open items".

| Criterion | Evidence |
| --- | --- |
| 1 Vocabulary | `scripts/differential-everyday.py`: 7,685 of 7,686 key sequences give the same text, cursor, registers (including `/`) and marks as Vim, in 16 groups (find, word, percent, paragraph, screen, ident, object, scroll, shift, increment, reselect, replace, visual, autoindent, insertkeys, completion). Every command in the "Wall" table has at least 5 cases; the inputs include Japanese text, combining characters, tabs, empty buffers, line and buffer boundaries and failing searches. The one mismatch is listed under "Open items". |
| 2 Repeat and undo | The corpus repeats each changing command with `.` and undoes it with `u` (for example `>>.`, `\x01.`, `RXY\x1bj.`, `vjJ.`, `Vj>.`, `di{.`, `dap.`, `GA\x0e\x1bj.`, `>>u`, `RXY\x1bu`, `yiwwviwpu`). |
| 3 Options | `autoindent`, `shiftround`, `softtabstop`, `smarttab` and `nrformats` (with `+=`) are set with `:set` in 200+ corpus cases and from the configuration file in `scripts/pty-everyday.py`; the option completion test lists their defaults. |
| 4 Scrolling | The `scroll` and `screen` groups (225 cases) check `Ctrl-F` `Ctrl-B` `Ctrl-E` `Ctrl-Y` `zt` `zz` `zb` `z<CR>` `z.` `z-` and `H` `M` `L` on short, long and wrapping text, observing the top line through the cursor after `H`/`M`/`L`. `scripts/pty-everyday.py` compares the full 22 text rows and cursor of rust-vim and Vim in an 80×24 terminal after `Ctrl-F`, `Ctrl-F Ctrl-B`, `Ctrl-E Ctrl-E Ctrl-Y`, `40Gzt`, `zz` and `L`: all equal. |
| 5 Completion | The `completion` group (210 cases) checks forward and backward order, cycling back to the original text, `Ctrl-E`, `Ctrl-Y`, Enter, Backspace, `Ctrl-W` after completion, `ignorecase`, and `.`. In the real terminal the menu shows `values` and `value` below the word at the same rows and columns as Vim's (item text compared), and no menu appears for a single match. |
| 6 Real use | `scripts/pty-everyday.py` edits a 79-line Rust file with 31 steps using `/`, `f`, `ci"`, `Ctrl-A`, `Ctrl-X`, `%`, `>%`, `<%`, `>>`, `o` with autoindent, `Ctrl-W`, `Ctrl-N`, `}`, `di(`, `yap`, `P`, `*`, `ge`, `E`, the scroll commands, `R`, Visual `J`, `>`, `gv`, `<` and `dap`, then `:wq`; the 841 saved bytes equal Vim's. Negative control: with `noai` for rust-vim only, the script reports 5 mismatches (saved bytes and screens). |

Preserved conditions: `cargo test --workspace --all-features --locked --no-fail-fast` passes all 3,113 tests (0 failed, 0 ignored; 3,108 before this work after the first milestone, all passing). Two existing tests used `ci[` and `gi` as examples of unsupported input; Vim accepts both, so the examples became `ciq` and `gX`, which Vim rejects too. A third test lists every option's default and gained `nrformats` and `softtabstop`. Formatting and Clippy with all features and targets pass on the pinned 1.92.0 toolchain. The existing `scripts/differential-visual-objects.py` stops at the same first mismatch against Vim 9.1 as before this work (`va(i(d`, a known 9.1 change); because it stops at the first failure this says nothing about later cases, and the other existing differential scripts were not rerun. The build without extensions succeeds and the default build has no new dependency. In a release build on a 100 MB file, every new command took under 0.5 ms except two whole-buffer scans: `}` through a 100 MB paragraph without empty lines (0.67 s; Vim's `findpar` scans the same way) and the first `Ctrl-N` when every line holds a match (2.3 s; Vim also collects all matches before showing the first). An earlier `Ctrl-N` took 23.5 s on 10 MB because of a quadratic duplicate check; it now uses a hash set (0.19 s on 10 MB).

## Open items

- Resolved 2026-12-01: `wi<C-O>x<Esc>` on `x<Tab>y`. The cause was not `curswant` but `check_cursor_col()`, which lets the cursor stay after the last character while a `Ctrl-O` command runs; rust-vim now does the same for deletions, and also resumes after the last character when `curswant` is right of the cursor (`Ctrl-O j` onto a shorter line). See [the bug ledger](bug-ledger.md) B23/B24.
- Resolved 2026-12-01: the corpus has been run against pinned Vim 8.2.3995. `scripts/differential-everyday.py` matches all 7,686 cases and `scripts/pty-everyday.py` reports 0 mismatches after the fixes in [the bug ledger](bug-ledger.md).
- Completion from other loaded buffers is implemented but not covered by a comparison (every corpus case has one buffer).
- `Ctrl-N` and `}` on very large buffers take the time given above; neither is interruptible with `Ctrl-C` yet.

## Revisions

- 2026-12-01: the "Wall" table first said the example `init.vim` maps `Ctrl-F` as a workaround. That mapping belongs to the emacs-style key section and is a preference, not a workaround; the remark was removed. The rest of the evidence for the wall is unchanged.
- 2026-12-01: `H` with a count larger than the window, `vi[`/`vi{`/`vi<` on a one-character inner area, and Visual `P` follow the rules in the decision record, because the reference available here (9.1) and pinned 8.2 differ or may differ there.
