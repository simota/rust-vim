# Plan to preserve original bytes in filename substitution syntax

Status: T2 / revision 3. Freeze the comparison worktree for text replacement and do preliminary Engine implementation in a separate detached worktree `/tmp/rust-vim-filename-syntax-1216ac8`. Bring the change back to Root after the 19 pinned Native groups for text replacement and the acceptance commit. The overall goal still covers M0–M5 and release verification.

## Decision and evidence

The question is where to pass the original pattern and replacement bytes for filename `:s`/`:gs` so file requests, shell expansion, and completion use the same rules. Investigation covers Engine string substitution, Ex filename/shell/completion, the existing driver, and respective regressions. Root asynchronous I/O implementation needs no changes. `crates/rv-engine/src/ex.rs:598` already retains the original command as ByteText. Effect paths remain existing PathBuf.

The string API in `crates/rv-engine/src/substitute.rs:308` currently takes pattern/replacement as str, and the parser at `crates/rv-ex/src/filename.rs:108` holds str slices. The Ex filename entry point at `crates/rv-ex/src/executor.rs:1001` and shell expansion at `crates/rv-ex/src/shell.rs:121` reject consumed raw modifiers. Completion at `crates/rv-ex/src/filename_completion.rs:42` also projects suffixes to str (all inspected).

Native `/tmp/rust-vim-native-filename-syntax-1216ac8/native.json` (SHA256 `6880285e578a731c448f36f2f802f2c14b8cf9ab1844403b0fb775ed399f3354`) holds 136 inputs, 72 from 8 categories × 9 replacement forms and 64 from 4 pattern forms × with/without global. Pinned Big Vim 8.2.3995 `substitute()` and `fnamemodify()` matched result bytes/errors in all 136 (executed). Cases 130/131, overlong NUL inside capture parentheses, return the original input with E54. Native exits 1 for those 2 known errors. The first observer's failure from requiring exit 0 and the verbose E54 diagnostic are in first-native-failure. The corrected observer checks all 136 cases, the 2 error positions, and full E54 text.

The additional actual Ex baseline is `/tmp/rust-vim-native-filename-syntax-1216ac8/ex-baseline.json`. With the same 7 literal inputs in original commands, Native saved the body to all 7 expected paths, while the frozen Root driver matched the 1 Unicode control and differed for 6 original-byte cases (executed). Original Source was unchanged. Overlong NUL yielding an empty result stays in the 136 above and is excluded from the 7 actual saves.

## Chosen approach

Carry ByteText ownership and storage offsets through pattern/replacement. Use `as_str()` only to scan syntax and slice the original ByteText to extract fields. This follows existing text substitution with no separate raw position array.

- Add static Engine `substitute_filename_text(name: &[u8], pattern: &ByteText, replacement: &ByteText, global: bool, ignore_case: bool) -> Result<FilenameSubstitution, String>`. Keep existing `substitute_filename_bytes` and str APIs as conversion wrappers. Use Regex's existing `compile_string_text` and Replacement's existing `compile_text_mode(..., string_mode=true)`.
- Ex `Substitution` owns pattern/replacement ByteText, and `used` returns the original suffix storage offset. Pass suffix ByteText to `modify`/`modify_with`/`valid_unnamed`. Retain ASCII scanning of lexical/path modifiers. Reject before execution if consumed raw bytes fall outside the allowed pattern/replacement.
- Filename entry, shell expansion, and completion slice the suffix from original source and pass it to the same parser. Io requests such as `:p` remain ASCII String. Reparse the original command on resume and keep returned path count and existing request ID checks. Advance original source by result `used`, independent of output byte length.
- Recoverable regex diagnostics retain both original filename/value and diagnostic, passing them to subsequent modifiers such as `:t` and the existing display/ACK. Unsupported regex/expression substitution and empty expansions still fail as before.

Cost is 1 Engine, 2 Regex, 4 Ex, and 1 existing driver file, plus tests/CI. Adding a raw position array next to the str API would require caller-specific offset synchronization and more continuation state, duplicating ByteText ownership. Simply removing existing rejection would lose original bytes. No new persistent format, dependency crate, or external communication.

## Invariants and scope

Filename substitution does not change the buffer, search/substitution history, or registers. Name input NUL termination, CR/LF/string-mode, raw literals/quoting/case conversion/captures, and zero-width advancement follow existing Native rules. Keep existing str wrapper callers and return formats compatible. Of the 3 original raw rejection inputs, move the 1 filename replacement input to a Native positive case and retain the same 2 file option and +command inputs as rejection regressions.

Raw delimiters, raw file options, raw +command, all producer/display combinations, Native UB10, and M4/M5 are outside this connection's completion. Continue these separately as unmet work without moving them to known differences. open_questions is 0 (as directed by the goal, decide unspecified points from Native observations).

## Implementation order and verification

1. Pin Native136 as fixtures and confirm preliminary failures through the existing str projection path. Implement the typed Engine entry and existing wrappers, then check values/diagnostics for the same 136, history preservation, and existing string-mode/Native UTF8 6120.
2. Connect parser and file requests, testing raw pattern/replacement, chained modifiers, `:p` round trips, stale responses, and following bars. Connect shell and completion to the same owning type and retain original filename regressions.
3. Add only explicit byte input to the existing driver and preserve regular str output. Add an actual driver comparison for Native136 and actual Main comparisons for file editing/saving, shell argv, and completion. Confirm a control with one corrupted fixture expectation fails.
4. Run fmt/clippy/all Rust tests, builds with and without extensions, and debug examples/release. Pin comparison source/runtime/helper and compare existing string-mode179/byte regressions/Native UTF8 6120, filename PTY groups, and new inputs. After auditing, preserve evidence, update docs, and commit.

The plan fails if filename parser consumption differs from Native for the same ByteText fields, or if any of the 136 cases cannot share existing string-mode behavior. In that event, preserve the input and diagnose the parser/string-mode boundary before removing rejection. Current Native136 is the oracle. Product acceptance is separate. After implementation, replace these steps with verification results and leave the definitive type/API definitions in code.


Revision 2 isolation rule: The new worktree used copy2 for 1229 tracked/untracked Root files and recorded 1199 matching non-doc files in source-before.json. Build Rust only in the separate target. Leave text comparison followup source/runtime/helper intact. Limit Rust builds to 1 at a time and continue comparison with the same existing followup supervisor 1534231. Wait for the original 19 groups before bringing the next fix back to Root, and keep the next fix separate from the 19-group acceptance.


Revision 3: Preliminary verification falsified the assumption that calling existing compile_string_text alone passes all 136 cases. The ByteText API connection matched 128, with 8 overlong A/NUL differences. The first parser width fix passed new136 but broke 2 existing regressions for overlong star/combining marks, so it was reverted. After reading regexp_nfa.c:2139–2173/6356–6420 and getchr/skipchr in regexp.c at the pinned tag, retain atomization of pattern continuation bytes by canonical width and fix input-side marks matching to advance through source by the same canonical width. Retain raw NUL pattern termination in the lexer. Native136, additional matchstrpos48, existing Native32/negative lookahead, and all 852 Regex/Engine tests passed after the fix. The 48-case control actually recompiled with the old matcher exited 101 and passed again after restoring the fix. The first control, which did not recompile due to the old copy2 mtime, is preserved as invalid.

Original Ex raw rejection was 4 inputs, file3 + shell1. After observing Native actual write/printf with the same original inputs, move 1 file replacement and 1 shell case to positive coverage and retain the original 2 file option/+command cases. Add separate raw delimiter rejection. Preserve Native actual write replacement7 + original rejection1 + raw pattern16 as 24 fixtures and check save destinations, completion, and shell requests. Also check raw preservation after path resolution and stale IDs. Actual Main, actual driver136/existing6120, and all standard gates remain unverified at this stage.
