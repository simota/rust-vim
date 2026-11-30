# Substitution range boundaries in pinned Vim

We investigated invalid match ends in single-line substitution in pinned Vim 8.2.3995. The current line-boundary guarantee and its verification are at the end of this page.

## Scope and identity

We kept the original 44 cases in `scripts/probe-substitute-bytes.py` intact and ran all their input bytes and commands in GDB. All observations exactly matched the 44 pairs regenerated from the original script's case generation AST. The script SHA256 is `7946cd66b61352f7d1a978372da44ac75e9733a01cb8dfc0813fbecf7ec4d83a`.

The reference is the existing Vim 8.2.3995 Big ELF copied to an independent directory with identical bytes and mode. SHA256 before and after was `d9409827efd0cabea67f21ded8f95a510bdeb00e7096ba646bb5ac99e132d2fe`. There was no rebuild, backend change, or reference version change. The environment was limited to HOME/TMPDIR in owned directories and PATH/SHELL/LC_ALL/TERM. GDB initialization, auto-load, and debuginfod were disabled.

Source came from the Dockerfile-pinned upstream tag `v8.2.3995` archive (SHA256 `0ee1c1dd0269939e67a9904174b4f6cc8c1767c415ceb7a836c17a2db5185adb`).

## Observed mechanism

`find_match_text` in `src/regexp_nfa.c:5657` initializes width `len2` after locating the leading candidate using `MB_CHAR2LEN(regstart)` instead of the input character. With `%s/K/X/gi` on case0 input `k`, just before cleanup we observed `regstart=8490`, `col=0`, `len2=3`, `reg_ic=1`, and input `6b 00`. NFA returned success 1 and start/end columns 0/3. The invalid end therefore already exists before substitution copying.

| Original case numbers | Observed end |
| --- | --- |
| 0–3 | 3 for 1-byte `k`, past end of line |
| 8–11 | 2 for 1-byte `s`, past end of line |
| 16–19 | Column 3 of `kKX`, inside UTF-8 for `K` |

All 10 existing saved-byte mismatches (0–3, 8–11, 17, 18) fall within these 12 cases. The other 32 showed no successful end of the same kind. Cases 16 and 19 already matched Rust saved bytes and remain matches in this investigation.

Additional breakpoints checked the 6 original E43 cases using `&` / `\0`. At the damage check in `src/regexp.c:2288`, remaining lengths were 2 for cases 1/2, 1 for 9/10, and −2 for 17/18, with `copy=1` and `*s=0` throughout. Character-wise copying passed the invalid byte end and stopped at NUL. Near `src/ex_cmds.c:4532`, the end column is passed to copycol, and near 4649 the remaining string is appended, so an end past the line can reach a path that reads bytes beyond the input as a string.

## Evidence and limits

Evidence is in `/tmp/rust-vim-native-boundary-c5082c1/`. Retain `debug/all44-boundaries.json`, `debug/damaged6-boundaries.json`, `debug/analysis.json`, and each case's raw GDB log and saved file. The initial single diagnostic hit an observation error reading NULL location data from a non-buffer search during startup, and that log was retained. The full original 44 excluded NULL and had 0 observation errors. Both pre-run predictions were confirmed.

Bytes beyond the input cannot serve as stable expected values. Retain the original 44 comparison inputs, assertions, and failed results as diagnostic evidence.

## Current boundary guarantee

Per single-line substitution in `docs/design.md` and the 2026-11-24 decision in `docs/decisions.md`, edits stay within the target line and replacements referencing an invalid whole match return E43. This behavior is recorded as a known difference. Permanent tests capture numeric ends using pinned Vim's `match()` and `matchend()`. They include a valid 1-byte end with parentheses as a control and confirm both count 1 match with count-only `n`. For rust-vim, pin diagnostics, original file preservation, and saved bytes under another name across 4 substitutions for each of the same 3 inputs. [Known differences](known-differences.md)
