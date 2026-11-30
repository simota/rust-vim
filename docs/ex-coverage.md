# M3 Ex Corpus Audit

2026-11-11. Initial audit implementation baseline `8165766` and additional quit verification baseline `79cedcc`. This audit covers the design document's Ex MVP table and the work instruction to have at least 5 cases per command and at least 100 total. The milestone exit criteria separately require differential agreement for all MVP commands. Counts use independent fixtures targeting a command. Repetitions within one fixture, cleanup `qa!`, and Ex commands used for observation do not count.

## Scope Rerun in This Audit

The following 5 scripts ran unchanged. All use real Ex entry points and compare text, cursor, register, and mark dictionaries with Native. `:e`/`:r`/`:w` are all file operations with different physical file comparison scopes, as shown below. CI calls all 5 scripts.

| Command | Permanent script (under scripts/) | Fixture count | Conservative lower bound per command | Physical file comparison |
| --- | --- | ---: | ---: | --- |
| `:d`, `:y` | differential-ex-lines.py | 170 | 48 each (first 2 text bodies × 6 ranges × 4 arguments) | Original file byte preservation |
| `:m`, `:t` | differential-ex-transfer.py | 194 | 72 each (first 3 text bodies × 6 ranges × 4 destinations) | Original file byte preservation |
| `:e` | differential-ex-edit.py | 36 | 36 | Existence and bytes for original, alternate, and missing paths |
| `:r` | differential-ex-read.py | 87 | 87 | No comparison of physical saved bytes |
| `:w` | differential-ex-write-range.py | 27 | 27 | Existence and bytes of original and alternate save destination |

514 fixtures total, including error conditions, empty buffers, and undo/redo. The lower-bound combinations were checked by reading the generation code directly, and total file counts by evaluating only fixture generation through the AST. The line-operation lower bounds include ranges that produce errors. The corpus covers successful and failed operations, and the figures 48/72 count both.

`differential-ex-read.py` has Native read the original file, then has Root read the same file, and compares full state without asserting saved bytes. Actual saves after reading and preservation of the original file are unverified by these 87 cases. Full state follows each script's observation contract. Separate option/history/error-message dictionaries fall outside these comparisons.

## Scope Pending Verification

The following identifies existing entry points and contributes zero cases to the 514 run in this audit. Earlier passes remain unverified for this audit until current per-command counts and executions are both available.

| MVP command | Existing entry point | Evidence needed next |
| --- | --- | --- |
| `:s` | differential-substitute.py / differential-replacement-history.py / differential-substitute-confirm.py / probe-substitute-counts.py / pty-substitute-counts.py | On 2026-11-14, all states for the original 112 count inputs and all 8 real PTY fields matched on pinned Big 8.2.3995. Verified saturated long, no visited line, colon, diagnostics, and success reports/ACK, and reconfirmed 3003 states from quoted 465 and old 963/126/480/global969. The 2273 Rust tests, 8 standard gates, 14 existing suites, and related terminal 370/open99 also passed. The 112 count cases are connected to CI. Addition observed in the pinned executable establishes behavior for that executable only. See [below](#substitution-command-reverification) for the latest substitution verification. |
| Time arguments for `:earlier`, `:later` | differential-ex-history-time.py | On 2026-11-14, implementation baseline 2105bfe and pinned Big3995 again matched all basic state, 5 history values, and original files for the original 410 inputs. Numeric and save-unit arguments have a separate 490-case contract below. |
| Real terminal display of `:undolist` | pty-ex-history.py / pty-undolist-screen.py | On 2026-11-14, the same baseline and reference again matched independent saved contents and full TTY for the original 54 inputs, and 208 full screens, footers, cursors, and full TTY for 42 inputs. This is separate from the 191 states below. |
| All of `:set` | differential-typed-options.py / differential-scoped-options.py / pty-ex.py | The 322 value sets and 42 real Ex states below passed. Unsupported termcode queries and similar cases remain open. |
| Queries, display, and related `:map` forms | differential-mapping.py / pty-mapping.py / pty-silent-mapping.py | The lower bound of 5 cases for each of 32 forms is confirmed below. Remaining query, special key, and display implementation and real terminal comparison continue separately. |
| All of `:!` | differential-shell-command-argv.py / pty-shell.py | The 17 argv and 17 real TTY cases below passed. The basic lower bound covers only part of external command behavior. |
| `:b`, `:sp`, `:vs`, `:tabnew` | rv-ex parser tests | M3 covers parsing only. Count implementation differential passes when verifying them in M4. |

The total of 514 alone cannot prove each MVP command meets its lower bound. The checklist's Ex command differential corpus and M3 exit criteria remain open. Additional verification below confirmed the `:q`/`:wq` lower bounds and the lower bounds for `:g`/`:v` and `:normal`. Current evidence for time arguments and undolist display is updated at the end. Continue the remaining audits for set and external commands and check against outstanding configuration and related work.

## Evidence

Save the 5 pre-run scripts, shared Native observer, ex-driver, SHAs, stdout/stderr, exit values, and AST generation counts in `/tmp/rust-vim-ex-coverage-8165766/`. Confirm that source/runtime SHAs match before and after execution. The 5 original scripts do not persist every fixture's full dictionaries on success. The saved evidence consists of actual comparison assertions for all fixtures and terminal 0 logs. Full dictionary JSON for all 514 was not saved. This reverification covers the 5 target suites only. Latest full CI, clean clone, performance, and fuzz passes are outside its scope.


## Additional Quit Verification (Baseline 79cedcc)

Fixed blanket rejection of leading window numbers and trailing counts for a single window. The 1914 Rust tests, including 2 new Ex tests, and 8 standard gates passed. Added 31 quit cases after the full original prefix of 86 main fixtures and retained the later 40. All 157, comprising 118 main and 39 later cases, passed with terminal 0.

The 31 quit cases include 14 accepted and 17 rejected. They cover 0/1/current/last/offset, positive and huge counts, unsaved rejection, extra arguments, invalid ranges, suppressed subsequent writes, and exit after undo. Each case sends identical input to Native and Root, with independently expected file sets, exit 0, and full termios restoration asserted for each. The wq lower bound uses six existing main cases at zero-based indices 11/12/55/56/57/58 (wq/wq!, unsaved rejection and force when saving under another name, and range saves with exit or rejection). Observer cleanup quits are excluded from the lower bound.

The PTY compares exit, saved bytes, continuation stopping on rejection, and all TTY attributes. Full registers and marks, all frames, and exact error wording remain unverified. The existing designed Latin1 rejection case retains its separate expectation. The per-command M3 audit continues, and current MVP and CI passes as a whole remain open. Multiple window selection belongs to M4, and interactive reversed-range confirmation is unverified.

Additional verification source, runtime, SHAs, original 126 and final 157 logs, exit values, Native source, and search results were saved to `/tmp/rust-vim-ex-exit-79cedcc/`. Runtime and source other than documentation stayed fixed during execution. The original observer does not persist all raw data or all fixture states on success, so the record lacks the complete raw results for the 157 cases.

`differential-quit.py` runs 50 forms across ordinary, `silent`, and `silent!` execution with saved and unsaved files, and compares exit, diagnostic bytes, subsequent settings, cursor, modified flag, and original files for 300 states against pinned Vim 8.2.3995. The additional 8 pairs in `pty-silent-enew-quit.py` compare interactive reversed-range confirmation and suppression, argument/count/range diagnostics, exit, and terminal attributes.


## Global, Normal, Mapping, and History (Baseline 3604e40)

Started 2026-11-11 and continued through 11-12. The 4 existing suites kept their inputs while generated values and per-command lower bounds were audited.

| Scope | Total fixtures | Conservative per-command lower bound | States and files compared |
| --- | ---: | --- | --- |
| global | 969 | 144 each for `g`/`global`, totaling 288, and 144 each for `v`/`vglobal`, totaling 288. 144 `g!` cases counted separately | Text/cursor/43 registers/71 marks and actual source bytes |
| Normal | 1288 | 297 each for `normal`/`norm`/`normal!`/`norm!`, totaling 1188 | Same as above |
| mapping | 591 | 5 each across 32 forms from 7 prefixes (empty/n/v/x/o/i/c) × map/noremap/unmap/mapclear plus 4 bang forms | Same as above plus auxiliary file sets, Native observer exit values, and full TTY restoration |
| earlier/later | 490 | 366 `earlier` and 238 `later`. Fixtures containing both overlap and are counted only once in the total | Text/cursor/43 registers/71 marks, actual source bytes, Native observer exit values, and full TTY restoration |

The first global/Normal/mapping runs returned terminal 0. The first history run returned terminal 1 with 4 differences. After fixing the wait for history observation completion, the 490 history cases and the 591 mapping cases with the default false also returned terminal 0. All 3338 states and actual file bytes matched across the 4 suites.

Extracted the spellings of the first 720 global cases and confirmed 144 each. The later 81 are Visual mode controls without global, so the g/v lower bounds use only their eligible subsets of the 969. The first 1188 Normal cases form a matrix that actually calls inner Ex normal. Later cases with only a Normal wrapper are excluded. Preserve the existing boundary between the Source Normal wrapper and subsequent undo/redo sent as Typed.

For the 5 cases per mapping form, the fixture command metadata was classified and the generation code was checked. History counts full command names in each fixture input once per command, even when repeated within a fixture. Counts include controls for rejected and incomplete operations alongside successful edits. Total counts alone do not establish lower bounds.

History cases 301/382/383/385 on the first run all had Native mode=c, with the preceding write in the colon register instead of the final history Ex command. In an independent control that held back the last Enter, the old timer sampled partial input, while the timer waiting for Normal mode and getchar(1)==0 sampled after executing the last history command. The regression waits for a marker confirming execution of the Native callback, then sends the same held-back byte and asserts both the old incorrect observation and the corrected completed state. Only history490 requests completion waiting. Other observations retain their final mode behavior. The 10-second deadline, 490 inputs, and full state and byte comparisons are preserved.

Root uses ex-driver for these comparisons. Full real application screens, diagnostic wording, and all option/history metadata fall outside this scope. Numeric and save-unit history are separate from reverification of time arguments. Native timer exit values are saved separately. Existing mapping case 19 explicitly expects Native observer exit 1 as part of the fixture.

Pre-run source and runtime, all generated fixture values, observed JSON, the original 4 differences, independent diagnostics, regression results, and 8 standard gate logs and SHAs were saved to `/tmp/rust-vim-ex-global-normal-3604e40/`. The 1914 Rust tests and all 8 gates passed, and ex-driver has the same SHA as the first run. Latest full CI, clean clone, performance, fuzz, and M3 overall remain open.

The cross-run audit before and after the fix normalized only fixture directory strings and confirmed that all 591 mapping observations, all 490 Root history states, and all 486 Native observations without an initial difference stayed unchanged. Within each run Native/Root dictionaries and actual bytes were compared directly. The observer, fixtures, Rust source, and ex-driver used by global/Normal also had the same SHAs before and after. The first history run's 4 differences and exit 1 remain separately recorded.


## Remaining Basic Corpus Lower Bounds (Baseline 37360a4, 2026-11-12)

With inputs, expectations, and deadlines unchanged, undolist191, scoped option42, typed option322, shell argv/cwd17, and real shell PTY17 all passed with terminal 0. Substitution963 and the 514 cases in the existing 5 file and line operation suites were reverified on the current executables and all passed. The 870 source entries and 4 executables had identical SHAs before and after.

| Check | Per-command lower bound | Comparison contract |
| --- | ---: | --- |
| undolist191 | Initial matrix of 120 ordinary inputs | Text/cursor/43 registers/71 marks, history seq_cur/seq_last/save_cur/save_last/time_cur, and source bytes. Uses Native test_settime and Root time events |
| scoped option42 | 42 fixtures including set | Same basic state plus local/global values of nu/sw/ic and original/alternate file bytes |
| typed option322 | 322 fixtures including set | Values for 8 options, query string on success, and whether an error occurred. Error wording is outside the contract |
| shell argv17 | 17 external commands | Actual argv/cwd byte arrays |
| shell PTY17 | 17 external commands | Child TTY, input, and exit diagnostic tokens, edited/saved bytes after ACK, parent exit 0, and full termios restoration. Full frames are outside the contract |
| substitute963 | First 48 ordinary substitutions | Text/cursor/43 registers/71 marks/source bytes |
| file/line514 | Lower bounds from the initial table reverified on current executables | Each script's existing contract. read87 still excludes saved bytes |

This identifies and verifies at least 5 basic fixtures each for the 19 commands implemented in M3 (w/q/wq/e/r/s/g/v/d/m/t/y/normal/earlier/later/undolist/set/map family/!). The map family separately has 5 cases for each of 32 forms. The total of at least 100 is established by confirming that all 170 ex-lines pairs of initial text and keystrokes are distinct, without counting overlapping command fixtures twice. Implementation of b/sp/vs/tabnew belongs to M4 and is outside this count.

Existing evidence covers q/wq saving and exit and the earlier 3338 states. The earlier final-source870 was checked directly against all source before the current run, and the CLI that ran q/wq also matched the current SHA. This completes the basic corpus lower bound. Full Vim behavior and MVP exit criteria remain open. Keep the substitution boundary guard as a known difference. Record remaining configuration and external command work separately.

Evidence is in `/tmp/rust-vim-ex-remaining-37360a4/`. All undolist/scoped/substitute and shell observations were saved. Existing scripts for typed option322 and file/line514 do not save full observation JSON, so their evidence is the success logs, executed source, and fixture generation contract. The first auxiliary audit stopped because substitute used vim for its Native field instead of native. It was rerun against the actual schema with original results intact. Rust, CI, and test source stayed fixed.


## Confirmed Substitution After Pinning the Reference to Upstream 3995

At baseline f4de1a9, the upstream 3995 runs for the old 963/126/969, quoted delimiter 465, and PTY26 passed. The 480 confirmation cases had 24 differences, comprising 14 exit cursors and 10 previous-position marks after undo. Clamping on exit had followed the Ubuntu-patched version. Keep virtual EOL based on independent timer observations for q/Escape/Ctrl-C/yq and pass Typed Ctrl-C Interrupted to the existing text cursor reporting API.

The same 480 inputs matched all states and files after the fix. The new Main4 matched all 24 lines and the cursor just after exit and after the following query, with independent saved contents, exit, and TTY. The existing 145 matched prompt arrival, saved contents, and TTY, and W10 30 matched all phases under its existing contract. 2002 Rust tests and 8 standard gates passed. Final audit had 954 entries/errors=[]. Evidence is in /tmp/rust-vim-confirm-canonical-f4de1a9/final. The earlier 2523 states are upstream results before the fix. A run of all 3003 with the final executable remains outstanding. Keep the 10 Native UB cases, 28 differences in 112 count diagnostics, all MVP, full CI on a current clone, performance, and fuzz open.

more/nomore. The 18 pty-more-ack.py cases compare full screens, independent saved contents, and TTY for typed/map/noremap and b/k/Up. The 15 pty-nomore-output.py cases compare all phases, saved contents and original files, and TTY for range/global print/global read and Enter/k/Up/dd/Ctrl-D. Arbitrary combinations of long output mixed with readonly and resize remain unverified.

More navigation. pty-more-navigation.py compares 8 cases for pending/completed ACK × Up/Down/PageUp/PageDown and the original 8 following-screen differences were fixed. pty-nomore-output.py retains the original 15 and adds 30 readonly reads × 5 responses for 20 cases. All phases, saved contents and original files, exits, and TTY matched and were added to CI.

External long output ACK. pty-more-ack.py keeps the original 18 inputs first and adds 18 long-output cases with seq 1 60, totaling 36. All partial/final frames, independent saved contents, and TTY match for more/nomore × typed/map/noremap × b/k/Up. Rust/Cargo and 6 runtime executables are unchanged from 3ebad39, and old ACK16/shell17 and real argv17 were reverified. Of the 69 PTY cases, shell17 follows its original TTY/save/diagnostics contract and is separate from the 52 full-frame cases.

Ex updates to Select membership data. differential-select-mapping.py uses 24 inputs from 4 commands × global/buffer × 3 variants, plus 4 abbreviations and 8 precedence/rejection/clear/script cases, for 36. Each command has at least 6 cases. It compares effective maparg definitions in 6 modes, rhs/remap/script/buffer, and whether errors occur. The new mapping-state-driver is specific to ASCII fixtures, leaving Select editing UI and full screens outside its evidence. All original 36 differences were fixed, and old mapping591 full state and original bytes and PTY47 saved contents and TTY restoration passed.

Mapping queries. differential-mapping-list.py adds 2 multiline raw C1 cases to the original 88, for 90. The original cases include 54 from 9 mode selections × remap/script × scope, 17 characters/key names, 3 ambiwidth cases, and 14 membership/order/prefix/undefined cases. It retains original Native redir output and removes only the leading newline to compare all whitespace and line order. pty-mapping-list.py retains the original 4 and adds 6 for bar cancellation/completion, nomore, and columns 79/80/81, 3 C1 mappings, and 2 existing termcode cases, for 15. It compares all 24 rows and cursor, post-ACK and following state, independent saved contents, original files, exit, and TTY. All original 88, original 4, column 80, and C1 failures were retained separately and fixed. Old Select36/mapping591/termcode1122 and existing PTY47/range21/resize26 were reverified. Final 2019 Rust tests, 8 standard gates, and audit3565 passed. Attribute colors and arbitrary combinations remain outside this evidence.

## Current Time-Based History and Undolist Display Evidence (Baseline 2105bfe, 2026-11-14)

The 3 existing scripts ran serially without changes and with their original deadlines on pinned Big Vim 8.2.3995 (SHA d9409827efd0cabea67f21ded8f95a510bdeb00e7096ba646bb5ac99e132d2fe). Time410, history PTY54, and undolist42 inputs with 208 screens all returned exit 0. SHAs and modes were checked before and after comparison for all 10 used executables, including the 8 actual runtime executables and additional history-screen/terminal-app-driver, all source, reference Vim, and helpers.

Time410 compares text/cursor/43 registers/71 marks, seq_cur/seq_last/save_cur/save_last/time_cur, and original file bytes. It also retains Native's full undotree and observer exit value, with full Native/Root tree agreement outside the contract. Each of the 54 PTY cases compares independently expected saved contents and full TTY restoration. Full frames are outside that contract. Undolist42 compares all cells, footers, and cursors for 208 screens along with terminal restoration. Native original files are saved separately from evidence of actual Root saves.

Evidence is in /tmp/rust-vim-history-audit-2105bfe. Audit 21611/errors=[], prediction confirmed, and all workers and children exited with OS handles gone. Product code changes totaled 0. The prior 2273 Rust tests and 8 standard gates passed at 2105bfe acceptance and were not rerun here. The M3 parent, remaining set/file/external contracts, 10 Native UB cases, full CI on a current clone, performance, fuzz, and the overall goal remain open.

The isolated re-audit at baseline `111b38e` captured pinned Vim for case 404 just after save and before queued Ctrl-R was processed, yielding 1 difference out of 410. Controls with save delays of 100ms and 250ms reproduced it. The existing capture condition that checks for pending input as well as Normal mode was applied to time arguments. All 410 original inputs passed with time injection and full comparison of text, cursor, registers, marks, 5 history values, and file bytes. After normalizing temporary directory names, pinned Vim case 404 was the only observation that changed between runs. Evidence in `/tmp/rv-m3-corpus-111b38e.xPxKVO/` includes `differential-ex-history-time.original.json`, `differential-ex-history-time.fixed.json`, `history-404-delayed-write.json`, and `history-observer-barrier-*-timed-redo.json`.

## Original 4 Ordinary Confirmation Screens (Implementation Baseline 7f1aa7e, 2026-11-14)

An additional audit after fixing the waiting test that blocked full CI found 4 differences where the prompt stayed in Japanese only for ordinary confirmation. Initial prompt equality was asserted after collecting all 4 original inputs, and the initial failing results were saved with the exact wording unit test in Engine. After fixing 1 literal and keeping the original Native observations, all frames and cursors for the initial 4, after answering, and after the following query matched, along with independent saved contents and TTY.

The 480 existing full states and original files, and confirmation save145/readonly30/report180 also passed again. The latter 210 screens retain the existing status line projection, and the 145 follow the prompt arrival, independent save, and TTY contract. The 2274 Rust tests, 8 standard gates, and 8 actual runtime executables passed. Audit 41219/errors=[]. Evidence is in /tmp/rust-vim-confirm-prompt-7f1aa7e. The full MVP and full CI remain open.


## Substitution Command Reverification

With the `3bda06d` executables fixed, the ordinary987, confirmation480, quoted delimiter465, original byte delimiter237, substitution history126, and count112 corpora matched Vim 8.2.3995. Real terminal runs passed 145 cases for awaiting confirmation and save, 10 pattern diagnostics, 121 default flags, 13 delimiters, 112 count cases, and 13 count-specific cases. Cursor and completion report after confirmation also matched.

Boundary guards for anomalous case-insensitive match endpoints were verified in 12 cases. A separate case conversion comparison matched 12 text and 10 save cases and confirmed 2 Latin1 save rejections. [Known differences](known-differences.md)

SHA-256 values were compared for scripts, executables, and reference Vim. The 112 count states, all 8 real terminal fields, and 13 count-specific cases were rerun with the same executables. Evidence is in `/tmp/rv-substitute-audit-3bda06d.8IVGfK/`. The checklist tracks the M3 exit criteria.

## External Command History, Quoting, and Response Screens

| Scope | Items compared | Result |
| --- | --- | --- |
| `:!` without a range and history | Empty and unset history and history with original bytes, consecutive `!`, and backslashes. Child arguments and launch counts | 315 matches at `3e1c7c5`. 26 real terminal pairs also checked terminal attribute restoration |
| Range filters, `:read !`, and `:write !` | Temporary files and pipes, empty arguments through ordinary commands, and `shellquote` and `shellxquote`. Child arguments and stdin, text, cursor, modified flag, and original files | 72 pairs matched at `403b009`. 6 real terminal pairs through actual `/bin/sh` also checked saved bytes, terminal restoration, and input sent on write |
| `E486` after shell | Enter, Ctrl-L, and movement, split input of `:set nu` and `:set nu?`, and screen after submission | At `403b009` all phases matched for the first 3 sequences. For split input the intermediate screen at the waiting boundary differed, while the screen captured with another 120 ms after submission and all later screens matched |

The follow-up on response screens exited with `:q!` and compared screen, cursor, preservation of original files, and terminal restoration. These cases are outside the save verification count. For the known input order the state matched through submission. Matching event timing remains unverified. The checklist tracks differential coverage of external commands overall and M3 exit criteria.

Evidence consists of comparisons and real terminal logs in `/tmp/rv-m3-shell-history.2jEyet/`, `/tmp/rv-m3-filter-shellquote.sbO9Ze/`, and `/tmp/rv-m3-serialized-ci.a0foFn/`.


## 2026-11-26 Filename and Ex Re-Audit

A candidate that compares relative and absolute names using the working directory was reverified against pinned Vim 8.2.3995 in 12 suites covering 5,303 states in total. SHA-256 matched for ex-driver and pinned Vim across both test directories. The ordinary substitution case boundary data and comparison scripts were checked before and after execution.

| Scope | Cases verified | Items compared in each suite |
| --- | ---: | --- |
| Edit, read, range write, and quit | 116, 87, 27, 300 | Text, movement, and state. Edit, range write, and quit also compare destinations checked by their scripts, and quit compares diagnostics |
| Line deletion and yank, move and copy | 170, 194 | Observed state and original file preservation |
| Global, Normal, and mapping | 969, 1,288, 591 | Observed state and the original and auxiliary files checked by each script |
| History, local options, and ordinary substitution | 490, 84, 987 | Text, cursor, marks, and other state. History also compares history numbers, local options compare local and global values, and ordinary substitution compares original file preservation |

Evidence is in `ex-audit-replay-latest` and `file-audit-latest` under `buffer-path-identity-latest`. The progress record tracks verification of the implementation that adds same-inode comparison for alternate names and full CI from the latest commit.


External command comparisons on the same buffer identity candidate matched 17 argument, 75 read/write, 96 redirection, 54 newline and 2 real terminal pairs, 150 I/O and delayed read, and 468 filename substitution cases. The real terminal TTY/save26 pairs, command display/original bytes12 pairs, and screen, command continuation, retained screen, and resize suites were also compared with pinned Vim.

The command display and real TTY tests each stopped on 1 case in the first run on regular disk. Command display stopped at a terminal attribute check after 200 ms, and real TTY stopped waiting for a save after child completion. After all inputs passed on tmpfs, the 12 and 26 pairs were rerun on ordinary `/tmp` with identical inputs, comparisons, and deadlines and passed. In the standalone save-wait control, 3 syncs on regular disk completed in 0.143, 0.280, and 0.301 seconds. Evidence is in `disk-final-status.tsv`, output JSON, and `sync-traces` under `shell-audit-latest`.


### Additional External Command Comparisons

The product executable at `0f90e1b` was compared with pinned Vim 8.2.3995 on 17 additional input suites. They include ordinary external commands, 49 filename quoting cases, 225 filename character and diagnostic cases, 36 cursor references, 70 shell settings, 42 launch flags, 9 execution failures, 28 temporary file/pipe original byte cases, 144 empty shell states and 32 real terminal pairs, 7 standalone empty shell pairs, 38 silent real terminal pairs, 46 read pairs, 27 write pairs, terminal codes, unnamed files, and shell completion.

Suites that check expected temporary names on regular disk were rerun in `/tmp`. The completion comparison data was checked. Real terminal tests for empty shell and silent waited for diagnostics, return from the shell, and text and cursor restoration with the existing limits, and passed all original screen comparisons. Evidence is in `shell-supplement-latest`, `empty-filter-ready-latest`, and `silent-autowrite-ready-latest`. With the earlier comparisons, 29 external command suites passed.


### Option Value Completion

Collected 36 declared numeric and string options from the command line in pinned Vim 8.2.3995. Compared 1,065 default and 1,065 explicit settings across full and abbreviated names, 3 scopes, and 5 operators. The default checks verified 30 designed `fileencodings` differences, and all explicit settings matched. Numeric wildcharm matched 527 cases and entered filename completion for shell and viminfofile matched 360 cases including original bytes, whitespace, HOME, and environment variables.

The 12 existing completion suites include values, terminal code names and values, redraw after diagnostics, special startup keys, candidate cycling and listing, and environment variables and identifiers. Environment variables and identifiers were rerun with the required comparison data, and all suites passed. Evidence is at the targets of `/tmp/rust-vim-m3-option-matrix-latest` and `/tmp/rust-vim-m3-option-path-latest`.
### Settings and Mapping

The product executable at `0f90e1b` was compared with pinned Vim 8.2.3995. The 16 suites cover settings types, scope, restoration, bulk reset, original bytes, pinned terminal codes, modes and mapping attributes, queries, completion, and real terminal output. The 138 settings output pairs compared screens, saves, and terminal restoration. Also passed were 322 option value and diagnostic states, 336 mapping key lexer states, 84 terminal code defaults and 36 operations, and 56 real terminal mapping cases. The 2 suites missing terminal code definitions and a copy of the terminal driver ran to completion with the same tests after supplying the fixed inputs. Results and inputs are saved in `status.tsv`, `replay-status.tsv`, hash listings, and logs in the directory pointed to by `/tmp/rust-vim-m3-settings-scope-latest`.

### Saving to Another Name for the Same File

Compared saving through relative and absolute paths, `..`, symbolic links, hard links, and a different file. The 27 existing range-save states and 22 additional states matched in saved contents, modified flag, current and alternate filenames, diagnostics and subsequent Ex, inode, and link layout. Real terminal runs used `:wq` and `:wq!` with 4 path forms pointing to the same file. The 8 pairs verified save, exit, link layout, and terminal restoration. The `:wq` completion wait on regular disk was preserved, and the 8 real terminal pairs ran to completion in temporary memory. Evidence is in `verify-latest` under the directory pointed to by `/tmp/rust-vim-m3-write-alias-latest`.

### Integrated Comparison of the 19 M3 Commands

Compared 19 commands against pinned Vim 8.2.3995 using 17 existing suites. At `0f98e37`, 15 suites matched, including read, edit and quit, line operations, global, Normal, numeric/file/time history, undolist, settings, mapping, and shell argv and real TTY. The isolated substitution run lacked the upstream case table. It was rerun with the same commit's table as a fixed input and matched all 987 states. The commands and lower bounds correspond to the [basic corpus table](#remaining-basic-corpus-lower-bounds-baseline-37360a4-2026-11-12).

A filename warning regression found by real terminal `pty-ex.py` was fixed by retaining the warning during alias matching. In the candidate with the fix, 55 save states and 12 Rust warning tests passed. All 119 `pty-ex.py` conditions, encodings, Normal and global continuation, and Visual mode conversion ran to completion. Input, pinned Vim, and executable hashes were compared in each evidence directory. The baseline results are at the target of `/tmp/rust-vim-m3-mvp-latest`, and the corrected results and source are at the target of `/tmp/rust-vim-m3-warned-alias-latest`.
