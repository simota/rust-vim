# Bug ledger (2026-12-01 bug hunt)

Expected behavior is pinned Vim 8.2.3995 (`vim -u NONE -N`, `backspace=indent,eol,start`),
observed through `scripts/differential.py` (a pty, one key every 10 ms) unless noted.
`docs/known-differences.md` lists the intentional deviations; nothing below is one of them.

Found by random differential fuzzing of the README's everyday vocabulary
(`scripts/differential-fuzz.py`), then minimised by dropping keys and lines,
and by running the corpora that had only been compared with Vim 9.1
(`differential-everyday.py`, `differential-everyday-ex.py`,
`differential-errorformat.py`, `differential-received-characters.py`,
`pty-everyday.py`, `pty-quickfix*.py`) against the pinned 8.2.3995 for the
first time.

Why the existing checks missed them: the fixed corpora compare only the
lowercase marks and the `/` register (`'[ '] '. '< '> '^ ''` and `".` were
never observed in the everyday corpus), the everyday corpora had never run
against 8.2, and none of these scripts is in CI, which only builds (owner
decision `a73ee4a`).

States: suspected, confirmed, fixing, fixed (awaiting verification), verified,
blocked (external), not a bug.

| ID | Summary | Reproduction (text / keys) | Vim | rust-vim before | Cause | State |
| --- | --- | --- | --- | --- | --- | --- |
| B01 | Visual `:` leaves the cursor where it was | `one\ntwo\nthree` / `Vj:<Esc>` | cursor 1:1 | 2:1 | Vim runs Visual `:` as OP_COLON, which puts the cursor on `oap->start` before the command line opens; rust-vim only left Visual | verified |
| B02 | A failed `Ctrl-A`/`Ctrl-X` is not the change `.` repeats and is no undo step | `long last` / `x<C-A>.` and `x<C-A>u` | `ong last` | `ng last`, `long last` | `nv_addsub()` prepares redo and `op_addsub()` saves the line for undo before looking for a number; rust-vim cancelled the change | verified |
| B03 | `gu`/`gU`/`g~` over an empty exclusive region in column 0 change nothing | `X` / `gu0`; `AB\nXYZ\nQ` / `jgu0` | `x`; `AB\nxyz\nQ`, `']` 1:3 | unchanged | `op_tilde()` turns an exclusive end inclusive with `dec()`, which fails at 1:0 and moves to the previous line's end elsewhere | verified |
| B04 | `{` in a one-line buffer stays in column 0 | `foo` / `{`, `$d{` | cursor 1:3; `fo` | 1:1; `o` | `findpar()` moves to the last character (inclusive) whenever it ends on the last line, in both directions | verified |
| B05 | Visual `J`/`gJ` on the last line and `[count]J` that is clamped to one line put the cursor in the wrong column; undo after Visual `J` returns to column 0 | `ab cd` / `wvJ`, `w3J`; `ab\ncd` / `lvjJu` | 1:4, 1:1, 1:2 | 1:1, 1:4, 1:1 | OP_JOIN runs with the cursor on `oap->start` and only beeps past the last line; `do_join(1)` puts the cursor in column 0 | verified |
| B06 | Linewise `g~`/`gu`/`gU` (`2g~~`, `g~j`, `gUG`, Visual `V`) move the cursor to column 0 | `abc\nlong last` / `l2g~~`, `lgUG` | cursor 1:2 | 1:1 | the cursor stays on `oap->start`; only the `'[` mark goes to column 0 | verified |
| B07 | `>`/`<` set `'[` to column 0, `']` to the start of a multibyte last character, and undo to the old cursor | `mn op qr` / `3Aab<Esc>2<<`; `é ü ñ` / `>>`; `end` / `l>>u` | `'[` 1:14; `']` 1:9; cursor 1:1 | 1:1; 1:8; 1:2 | `op_shift()` sets `'[` to `oap->start` and `']` to `STRLEN()-1`, and saves undo with the cursor on `oap->start` | verified |
| B08 | Normal `Ctrl-A` sets `'.` to the number | `foo 12` / `<C-A>` | `'.` 1:1 | 1:5 | `op_addsub()` reports the change with `changed_lines(lnum, 0, ...)` | verified |
| B09 | Replace-mode Backspace does not move `'.` | `foo` / `Rxy<BS><BS><Esc>` | `'.` 1:1 | 1:2 | `replace_do_bs()` restores the character with `ins_char()` | verified |
| B10 | Counted or repeated Replace sets `'.` to the start of the repeated run | `x` / `2Rab<Esc>` | `'.` 1:4 | 1:3 | `insertchar()` batches queued characters with `ins_str()` only outside Replace mode | verified |
| B11 | Visual `r` sets `'.` to the end of the area and changes marks in an empty buffer | `abc def` / `wVr*`; empty / `Vr*` | `'.` 1:1; no marks | 1:7; marks set | `op_replace()` reports the change at `oap->start` and returns early in an empty buffer | verified |
| B12 | Visual `p`/`P` leave `'<`/`'>` on the replaced area, and an empty register skips `'[`/`']` | `one two` / `yiwwvlp`; `abc` / `$vp` | `'>` 1:7; all four 1:2 | 1:6; 1:3 | `nv_put()` reselects the put text (`'[`..`']`) for `gv`; `do_put()` sets `'[`/`']` to the cursor before E353 | verified |
| B13 | A linewise case operator ending on an empty line puts `']` one line up | `  \t d\n\n` / `gu2j` | `']` 3:1 | 2:1 | the exclusive "end in column 0" adjustment was applied to linewise ranges | verified |
| B14 | Leaving Insert mode after `Ctrl-O` replaces the change `.` repeats, the `".` register and `'[`/`']` with an empty insert | `abcd\nefgh` / `iab<C-O>0<Esc>j.` | `ababcd\nabefgh` | `ababcd\nefgh` | `edit()` restarts with `arrow_used` set, so only typing starts a new insert (`stop_arrow()`); rust-vim started a fresh insert | verified |
| B15 | Insert `Ctrl-T`/`Ctrl-D` leave `'.` unset and `'[` where the insert started before the indent changed | `\ta b` / `$i<C-D><Esc>` | `'.` 1:1, `'[` 1:3 | unset, 1:4 | `change_indent()` reports the line from column 0 and moves `Insstart` by the indent change | verified |
| B16 | The `''` mark check runs when Insert mode starts instead of when it ends | `  ab` / `Ax<C-D><Esc>` | `''` 1:1 | 1:3 | `checkpcmark()` runs at the end of `normal_cmd()`, after `edit()` returns | verified |
| B17 | The startup position is not in the jump list, so `Ctrl-O` cannot return to it | file `ab` / `l<C-O>x` (real terminal) | `b` | `a` | `main()` calls `setpcmark()` after loading the files; the differential drivers now do the same | verified |
| B18 | After Visual `:` from a cursor past the end of a line, `x`, `dw`, `l`, `p` and `~` differ in registers, marks or cursor | `one\nab two` / `jwvk:<Esc>x` | `""` = `''` | `""` unset | Vim keeps the Normal-mode cursor past the end of the line; rust-vim commands assume a cursor on a character. Text matches; see known-differences | blocked (design) |
| B19 | Replacing every line with Visual `p` leaves `'.` on line 2 of a one-line buffer in Vim | `a\nb` / `yyVGp` | `'.` 2:1 | 1:1 | `nv_put()` deletes the leftover empty line with `deleted_lines()`, which records a change below the last line; rust-vim keeps marks inside the buffer | not a bug (known difference) |
| B20 | `vi[`, `vi{`, `vi<` on a one-character inner area do not grow to the enclosing block | `x [a[b]c] y` / `5lvi[d` | `x [] y` | `x [a[]c] y` | `current_block()` grows an area that is not bigger than the Visual area for every pair in 8.2; the code followed Vim 9.1 because 8.2 was not available when it was written | verified |
| B21 | Counted `H` stops at the window and `L` misses `cursor_correct()` | 60 lines / `d30H`; `<C-F>30L` | 30 lines deleted; cursor 22:1 | 23 lines; 15:1 | 8.2's `nv_scroll()` counts from the top line, and only outside an operator `cursor_correct()` brings the cursor into the window (9.1 changed `H`) | verified |
| B22 | `:marks`, `:jumps`, `:registers`/`:display` and `:ls` remove the typed command line above their output | `:marks<CR>` | `:marks` kept on the row above | row blank | the Vim listings start with a newline, so the command line scrolls up with them, as `:set` already did in rust-vim | verified |
| B23 | A deletion run with Insert `Ctrl-O` moves the cursor onto the last character, so Insert mode resumes before it | `abcd` / `$i<C-O>xx<Esc>` | `abcx` | `abxc` | `check_cursor_col()` lets the cursor stay past the end of the line while `restart_edit` is set | verified |
| B24 | After Insert `Ctrl-O j`/`k` onto a shorter line, Insert mode resumes before the last character | `abcdef\nab` / `4li<C-O>jZ<Esc>` | `abcdef\nabZ` | `abcdef\naZb` | `edit()` appends when `curswant` is right of the cursor; rust-vim only checked `$` (open item in everyday-vocabulary-plan.md) | verified |
| B25 | After output and the hit-enter prompt, typing `:` and another command clears the earlier output instead of scrolling it up | `:1,3p<CR>:1,3p<CR>` | first output still above | rows blank | Vim continues the message scroll for a command typed at the prompt; rust-vim starts a new output. Screen only | confirmed, open |
| B26 | A message stays on the command line after an edit that scrolls the window | `:set ts?<CR>dd` (also after `E486`) | command line cleared | message kept | `win_do_lines()` sets `clear_cmdline` when it scrolls part of the window; rust-vim clears only text-cursor messages. Screen only | confirmed, open |
| B27 | `ip`/`ap` after a counted `v` on one line extends instead of selecting the paragraph linewise | `one two.three` / `3vipd` | `` | ` two.three` | `current_par()` extends only an area that spans lines, or a linewise one whose paragraph starts on the cursor line | verified |
| B28 | `[count]zz`/`zt`/`zb`/`z<CR>` move with the wanted column and are not jumps | `abc\ndefgh` / `$2zz` | cursor 2:3, `''` 1:3 | 2:5, 1:1 | `nv_zet()` calls `setpcmark()` and keeps the byte column with `check_cursor_col()`, leaving curswant alone | verified |
| B29 | Visual `~`/`u`/`U` ending on the NUL of the last line uses an inclusive end | `Q\nQ\nQ` / `Gxv~` | `']` 2:2 | 3:1 | `do_pending_operator()` makes that area exclusive and `op_tilde()` decrements the end | verified |
| B30 | `Ctrl-O j` from Insert mode before a Tab uses the Tab's last cell as the wanted column | `x\tyz\nabcdefghij` / `li<C-O>jZ<Esc>` | `aZbcdefghij` | `abcdefgZhij` | `edit()` updates curswant in Insert state, where a Tab's column is its first cell | verified |
| R01 | Regression of B07 (this work): `:>` then `u` returned to column 0 | `a\n  b` / `j:><CR>u` | 2:3 | 2:1 | `op_shift()` saves undo with the caller's cursor (first non-blank for `:>`), not `oap->start` | verified (found by `differential-everyday-ex.py`) |
| R02 | Regression of B05 (this work): a repeated characterwise Visual `J` that fails kept the old column | `日本語 テキスト\nかな` / `vjJ.` | 1:1 | 1:23 | the redo start is the earlier of the old cursor and the replayed end | verified (found by `differential-everyday.py`) |
| N02 | Default `'errorformat'` and `%e`/`%k` differ from 8.2 | `:make` with GNU make's `make: *** [...] Error 1` line; `:set efm=%f:%l-%e:...` | an extra entry; E377 | ignored line; accepted | rust-vim uses the Vim 9.1 default (with the gmake lines) and its `%e`/`%k`, as recorded in decisions.md. With the 9.1 value given to 8.2, all 102 `pty-quickfix.py` cases match | not a bug (known difference) |
| N03 | Visual `A`/`I` in characterwise or linewise Visual | `abc def` / `vAX<Esc>` | `Xabc def` | unchanged | Vim runs the blockwise insert (`v_b_A`); blockwise Visual is outside 1.0 by user decision (known-differences) | not a bug (out of scope) |
| N04 | `:ls` filter flags listed as unsupported in known-differences.md | `:ls h+<CR>` | filtered | filtered | the flags were implemented later (`08d6c9a`) without updating the row; the stale row was removed | not a bug (documentation fixed) |
| N01 | `vnJ<CR>` ends in column 1 in the pty | `ab\ncd ef\ngh` / `vnJ<CR>` | 2:2 (pty), 2:1 (`vim -s`) | 2:1 | Vim flushes typeahead after E35 while keys are arriving; the same keys from a script agree with rust-vim | not a bug |
