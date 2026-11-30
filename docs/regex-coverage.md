# M3 regex support and verification

The reference is the same as CI: upstream Vim 8.2.3995 built with `--with-features=big`. Distinguish it from Vim with additional OS vendor patches. Select it at runtime with `RV_REGEX_VIM` and save the actual executable name and `--version` in the syntax and nonlinear artifacts.

## Support table minimums

Inputs with `requirement` in `scripts/differential-regex-nonlinear.py` are 120 explicit cases verifying each syntax in the support table. Assert at least 5 per label and 100 total without inferring syntax from strings. A Vim or Rust error in a supported case fails the check. Inputs without matches are compared as normal no-match results from both sides.

| Requirement | Label | Count | Input characteristics |
| --- | --- | ---: | --- |
| very magic / magic / nomagic / very nomagic | `magic_v`, `magic_m`, `magic_M`, `magic_V` | 6 each | Literal, dot, repetition, group, alternation, collection |
| Nongreedy repetition `\{-}` | `non_greedy` | 12 | Omitted/upper/lower/fixed counts, Japanese, magic switches |
| `\c`, `\C` | `case_flags` | 12 | 3 ignorecase/smartcase settings and 4 patterns |
| `\zs`, `\ze` | `match_bounds` | 12 | Start/end, multiple occurrences, captures, empty reported ranges |
| `\<`, `\>` | `word_boundaries` | 12 | Both ends, one end, Japanese, underscore, punctuation |
| `\%V` | `visual` | 12 | Start/end/both, alternatives, ASCII/Japanese byte ranges |
| Backreferences | `backreference` | 12 | Group1/2, repetition, Unicode, non-matches |
| `\@=`, `\@!`, `\@<=`, `\@<!` | `lookahead`, `negative_lookahead`, `lookbehind`, `negative_lookbehind` | 6 each | Positive/negative, ahead/behind, Japanese, matches/non-matches, variable width |

Append the 120 cases and 1 combination of repetition and assertion rejected by both implementations after the original 33,270. Compare match ranges, all 10 captures, raw capture bytes, and errors exactly across all 33,391. Preserve existing inputs for combining characters, newline/NUL, casefold, Native candidate selection, and state lifetime. The artifact is `target/regex-nonlinear-differential.json`.

## Audit against treating unsupported syntax as literals

Cross-check pinned Vim `nfa_regatom`, `nfa_regpiece`, and `nfa_regconcat` in `src/regexp_nfa.c` and engine selection in `src/regexp.c` against `Lexer::tokens`, `special`, `class`, `builtin`, and Parser in [ast.rs](../crates/rv-regex/src/ast.rs). For each recognized syntax family, verify the route to an implementation or an explicit error.

| Syntax family | Implementation behavior and evidence | Runtime evidence |
| --- | --- | --- |
| Magic, case flags, control characters, quoting regular characters | `tokens` interprets modes/characters. Undefined escapes that Native treats as regular characters also become literals | nonlinear, syntax, controls |
| Dot, start/end of line, word boundaries, capturing/noncapturing groups, alternation | `special` and Parser build the AST | nonlinear, basic regex, words |
| `*`, `+`, `?`, `=`, counts and nongreedy repetition | `special` and Parser interpret them and reject invalid numbers or missing operands | nonlinear, syntax, rv-regex unit tests |
| 4 assertions and `\1`–`\9` | Supported. Undefined references, `\@>`, and lookbehind with a number error | nonlinear, syntax, rv-regex unit tests |
| `\zs`, `\ze`, external captures `\z(` and `\z1`–`\z9` | Implement s/e. Other z syntax errors in `tokens` | nonlinear, syntax |
| `%` syntax | Supports only `\%(` and leading/trailing `\%V`. Interior Visual assertions, positions/marks/current position, file start/end, numeric characters, composing characters, optional character sequences, cursor, and engine selection error | syntax, rv-regex unit tests |
| `\&`, previous replacement `~` | `special` errors when magic treats them as operators. Quoted regular characters are handled separately | syntax |
| Built-in character classes | Supports `dDsSxXoOwWhHaAlLuU`. `fFiIkKpPZ` errors in `tokens` | syntax, controls, unit tests |
| `\_` extension | Implements only dot, collection, start/end of line, and supported builtins. Uppercase forms of unsupported builtins also error | syntax, controls |
| Collections/POSIX | Regular ranges and 12 POSIX classes are supported. ident/keyword/fname/tab/return/backspace/escape, numeric specification, recognized equivalence classes/collating elements, and ranges with newline endpoints error in `class` | syntax, controls, all-scalar POSIX comparison |
| Unclosed collection, multi-character equivalence-like notation, unknown escape within a class | Literal only when Native treats them as literals. Unknown escapes include the slash | All comparisons including syntax `string_oracle` |
| Combining backreferences/assertions with newline consumption | Compilation in [lib.rs](../crates/rv-regex/src/lib.rs) checks and rejects violations of the linewise contract | rv-regex unit tests |
| Depth, group count, backtracking limits | Parse/compile/runtime errors. No unlimited approximation | rv-regex unit tests |

`scripts/differential-regex-syntax.py` retains the original 2,045 inputs and their order and adds 100 cases for current position, mark comparison, external captures, unsupported uppercase classes, and numeric lookbehind. The 2,145 total comprise 1,765 supported matches and 380 explicit rejections. Native also errors in 47 rejections and recognizes the other 333, which Rust treats as unsupported. Exclude all 380 from Native match counts. The artifact's `cases[].rejected` and full results from both implementations distinguish them.

The audit covers the design table and AST/runtime contract above. Unsupported features return errors. Replacement string and Ex corpora, overall M3 exit criteria, and M4/M5 remain separate open items. Previous 30-minute parser fuzzing covers parsing only and is excluded from execution engine fuzzing.


## Complete Native UTF8 forms of 2–6 bytes

`differential-native-utf8-regex.py` has 34,446 observations: 24,076 range/physical capture results, 4,845 buffer start positions, and 5,525 explicit rejections under existing policy. Numeric characters, fFiIkKpP, and POSIX ident/keyword/fname retain the existing rejection policy and are omitted from match counts. cursor_start applies only Native cursor() normalization of composing-character positions to the comparison entry. The previous 24,192 direct search conditions are unchanged.

`differential-native-utf8-substitute.py` compares 2,890 saved-byte/cursor/undo-redo cases, the corresponding -filename.py compares 6,120 string substitution byte/error cases, and -states.py compares 566 u32 text/all register/mark/history/file option/actual saved-byte cases. pty-native-utf8-regex.py compares 36 real terminal save/undo-redo/terminal restoration cases. The reference remains pinned Vim 8.2.3995 (patch1-3995). System Vim with extra patches differs on block end marks and nonlinear cases and is excluded as a substitute.

This scope covers evaluation and capture conversion of complete original UTF8 units. The 8 standalone invalid byte capture differences and 4 leading ASCII rewrite differences in Visual lowercase found here were fixed later in 3615856. With executables based on 5e96605, existing `differential-native-case.py capture` 1,206 and `visual` 1,356 saved-byte/cursor cases, `differential-native-case-states.py` 120 text/register/mark/history/file option/saved-byte cases, and `pty-native-case.py` 48 save/undo-redo/exit/terminal restoration cases matched pinned Big Vim 8.2.3995. Evidence is in `/tmp/rust-vim-m3-case-audit-5e96605`. SHA/mode for all 1,072 source files, 2 executables, 2 helpers, and pinned Native were unchanged before and after. All 4 groups exited 0 and comparison processes finished. This corrects the open status of those 2 items. Partial captures/Native UB10 and overall M3 remain open.
