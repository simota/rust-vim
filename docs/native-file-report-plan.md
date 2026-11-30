# Plan to preserve original bytes in file reports

Status: T2 / PARTIAL. The overall goal still covers M0–M5 and release criteria. Per existing work instructions, do not ask questions, send data externally, or use subagents.

## Decision and evidence

Pass startup/edit/read/write names from the original OS bytes in Path into ByteText, and own the full report as ByteText. Use existing CommandLineEcho::message_echo for screens and unshaped Native conversion before termcap. Defer stringification until the last stage. Use MessageLine as the existing boundary for original bytes and display projection. Keep PathBuf and actual I/O destinations unchanged.

- Inspected: file_report_name in loading/startup_read.rs uses Path::display after shortening HOME, losing original bytes before loading.rs generates the report. TextCursorMessage in options.rs already owns bytes/display/lines but lacks a complete physical echo.
- Executed: 4 differences in main-first and a control with old Main. The additional collect-startup.py captured all 42 pairs across 14 categories × widths 80/40/20. 30 pairs differed on initial/moved, while original file/exit/TTY/redraw matched in all 42. Original Source, actual runtimes, helpers, and all outputs were preserved with hashes and attributes in red/.
- Inspected: pinned upstream vim-message.c:941 msg_may_trunc checks byte length first, computes full width with vim_strsize, subtracts mb_ptr2cells from the front, and advances by mb_ptr2len until remaining width is less than room. utf_ptr2cells in mbyte.c:1617 assigns 4 cells to an invalid standalone byte or overlong NUL. Rendered String width cannot reproduce this.

Replacing only the String name with Native display would lose the original bytes for saved reports, printf, and length. A new renderer would duplicate existing NativeScreen. Keep existing public String APIs as wrappers and switch Root to typed APIs.

## Sequence and verification

1. Connect original-byte name/report generation, left truncation, and physical echo in TextCursorMessage. Pin the 42 preliminary Native screens as fixtures and add tests that fail on the old implementation before implementing.
2. Move actual consumers for saved startup read/insert/put/substitute, Root config, confirmation, printf, and interrupts to typed reports. Root uses no String wrapper.
3. Fix the same loss in read/write/range/global/readonly reports while retaining existing reports, ACK, warning precedence, stale ID handling, and clearing. The initial 4 cases alone do not establish completion.
4. Pass the original Main20, additional 42, existing startup/edit/read/config/confirmation PTY, and required fmt/clippy/all tests. Pin source/runtime/helper during comparisons and audit before and after.

The assumption fails if Native width or printf differs from the existing formatter/NativeScreen. Check against the 42 preliminary cases and additional Native observations for configuration read/confirm. Diagnose any differences before making changes.

## State and diagrams

```mermaid
flowchart LR
  P[Original PathBuf bytes] --> H[Shorten HOME prefix]
  H --> B[ByteText name and suffix]
  B --> T[Left truncate by Native width]
  T --> R[Owned ByteText report]
  R --> M[MessageLine and physical echo]
  M --> V[View]
  R --> S[Startup continuation and Root config]
  S --> F[Unshaped output for printf]
```

```mermaid
sequenceDiagram
  participant IO
  participant E as Editor
  participant S as Startup
  participant V as View/Tui
  IO->>E: request ID + Loaded
  E->>E: Check owned ID and warning precedence
  E->>E: Generate full original-byte report
  E->>S: Take typed report
  alt Regular screen
    E->>V: Physical echo matching current message
  else Initial confirmation
    S->>V: Printf typed report
  else Stale response or higher-priority warning
    E->>E: Keep existing ignore/warning behavior
  end
```

This plan excludes changing actual I/O names, redesigning filename syntax, and separate M4/M5 features. All remain within the overall goal as applicable. Open: implementation and full verification above are UNVERIFIED. Update each state in this plan to reflect execution results after implementation.

## Phase 1 results

- The preliminary test in `native_file_reports.rs` detected the old String projection with an FF name and exited 101. All 42 examples passed with new generation, left truncation, and physical echo.
- All Main42 cases matched in `first-runtime`. The original 20's five/write case captured a screen before save completion and exited 1. We preserved the original helper, inputs, all screens, raw data, and events, and confirmed that written's offset followed the first Ctrl-L and Root was also displaying the save in progress.
- With only the observation completion condition added, `second-runtime` matched all 42 + 20. There were 0 pre/post differences in Source1207/runtime4/helper3. All Source, actual runtimes, and helpers for both runs are in their respective preserved directories.
- After adding 2 permanent scripts and assertions for original-byte take and Resize clearing, Root's 10 standard commands and Native comparison from permanent locations are running. Acceptance of the full latest version remains UNVERIFIED.
- Phases 2/3 are unimplemented. Root config still calls the old public String wrapper, and original bytes are still lost in startup_substitute and read/write/range. Resolving the initial 4 differences does not complete file reporting or M3.

## Startup state boundary found in phase 2

Additional confirmation after edit via environment variables differed in 6 pairs on both Root and the initial typed continuation implementation. `startup_terminal::poll_with_input` waits only for ContinueInput/LoadFile/LoadFileConfigured and returns at ExpandFilename. The app then calls Terminal::enter, so the subsequent confirmation uses raw input instead of Native's cooked input. Across 14 pairs including ASCII controls, 7 old Root io-first pairs had the same differences, confirming the cause extends beyond original bytes.

The isolated fix shares filename worker submission between the regular app and startup, and waits during startup for the owned request IDs of ExpandOption/CompleteFilename/ExpandFilename/ModifyFilename/ResolveFilename. Send CancelFilename to the same registry and return to existing Startup::handle on interrupt. Keep running the startup loop through the subsequent question/Load before entering regular terminal mode.

```mermaid
stateDiagram-v2
  [*] --> Source
  Source --> Filename: Request name resolution
  Filename --> Source: Owned ID completes
  Filename --> Cancel: SIGINT
  Cancel --> Source: Existing interrupt handling and cancellation effect
  Source --> Load: Request file load
  Load --> Source: Owned ID completes
  Source --> CookedQuestion: Startup confirmation
  CookedQuestion --> Source: Answer and Enter
  Source --> Terminal: Startup processing completes
```

In `config3`'s 14 pairs, old Root had 7 differences and exit 1, while fixed isolated Main matched all 14 and exited 0. Both sets of Source/runtime/helper had 0 pre/post differences, and all observations and isolated implementation are in config3-preserved. Regular diagnostic newlines differ from control characters in filenames and are preserved by existing MessageLine. All 31 config tests passed, including new tests for regular diagnostic newlines and raw filename startup history.

Permanent startup confirmation grew from the original 39 unchanged pairs to 53 by adding 14. All standard gates2 are running in the isolated worktree, with 12 Native groups to follow only on success. Full acceptance, integration into Root, and phase 3 remain pending. Root docs are authoritative. Do not use old docs copied into the isolated worktree to judge progress.

## Root acceptance of startup/edit

After Root integration and the post-diagnostic report fix, standard gates3 passed all 10 commands with 2389 Rust tests, 0 failed and 0 ignored. Native4 on actual Root runtimes passed all 5 groups (startup53/startup42/Main20/config11/startup I/O interrupt), with 0 source1210/runtime41/helper2 audit differences. filename136 golden, rerun Native, and driver also matched with the new actual driver. All Source, actual runtimes, helpers, 5 groups, and gates3 are in root-final-preserved.

This accepts phases 1/2. Phase 3 remains open, including 17 display differences in the additional I/O42, range/global/readonly/failure paths, and display interactions across all producers.

## Original-byte state and output bytes

In a supplemental pinned Native probe, v:statusmsg for an FF name includes original FF, while redir contains bytes converted to <ff>. Both preserve the original bytes for 5-byte values, and Arabic status/redir contain unshaped bytes (message-bytes/status-vs-redir.json). Therefore, Editor's file message_bytes and saved reports hold original bytes, and printf, screen, and collected output projections happen at their consumers. Keep the new raw preservation test independent of redir appearance. When typing range completion output, distinguish the two and capture both from Native.

## Phase 3: Regular I/O and reversed ranges

Generate regular read/write reports as ByteText and use existing Native echo for successful saves. Move reversed-range CompletionReport to ByteText and saved questions to MessageLine, distinguishing regular diagnostic newlines from original bytes. Only externally collected range completion bytes pass through the unshaped Native conversion. Remaining String generation for global/readonly and failure paths is outside this phase's completion.

- Native baseline: regular42 and reversed-range28 each failed with 17 display differences. Data/save/exit/TTY matched throughout.
- First fix: regular42 matched throughout, while reversed-range28 retained 4 read/write differences for 5/6-byte values. All Source/runtime/helper and results were preserved in io-runtime1-preserved.
- Additional cause: discarding Native's logical/physical cache across question → filename opening → completion report loses the e left over from the question. Reproduce Native's e with the same sequence in existing CommandLineEcho. PendingRangeConfirmation owns file_echo and only reuses it when it matches the completion text. Existing ID/cancellation/stale response rules stay intact.
- The new integration test covers 42 conditions across 28 Native inputs, also checking whether write initialization notification occurs. The new regular I/O test has 42 inputs. Existing range/save/read tests also passed. Native reruns all exited 0 for regular42/range28/existing81, with 0 audit differences.
- Permanent scripts/pty-native-file-io-report.py compares all phases, original files, independent saves, exit, TTY, and executable hashes for the same 70 pairs and was added to CI. All 70 from the permanent location matched. Standard gates4 passed all 10 commands and 2391 Rust tests, with 0 failed and 0 ignored.

Native7 groups on the latest runtimes are running in io-runtime4. Full group success and final runtime preservation are pending. Continue with remaining consumers such as global/readonly/failure paths and saved regular startup messages. Keep the M3 parent and overall goal open.


## Next fix for regular readonly read

- Executed: special-io-baseline preserved 14 global and 2 readonly display differences across 28 pairs. With Native 5/6-byte names, global command → opening → report produces `"~/inputtail" a3L, 16B`, and readonly W10 → opening → report produces `"~/inputtail" C[readonly] 3L, 16B`. HOME shortening alone does not resolve global's cache difference.
- Executed: context-echo-probe read Root's pinned rlib and wrote only output to /tmp. Drawing opening from each background with existing CommandLineEcho::message_echo and switching to the report with repaint_message matched both Native displays. Root source/runtime under comparison were untouched.
- Executed: readonly-native-red used Native fixtures for 14 categories, lost the expected C for five using the current pinned rlib, and exited 101. The same test checks the original-byte report and text. Evidence is /tmp/rust-vim-native-file-report-ecc2e98/readonly-native-red.log.
- Prediction: For successful reads with true PendingLoad.read_warning, carrying forward the W10 → original-byte opening → completion report echo will pass the same 14 categories. Use no new flag and preserve existing request ID ownership, stale response, cancellation, and warning precedence. Keep global/readonly history outside regular read as separate follow-up work.
- UNVERIFIED: product fix above, PTY recomparison of the original 14 pairs, related readonly/range tests, and standard gates. Freeze Root source/runtime until all io-runtime5 groups are complete and preserved.


## Final acceptance of regular I/O and reversed ranges

After the additional save error regression fix, standard gates5 passed all 10 commands with 2392 Rust tests, 0 failed and 0 ignored. io-runtime5 regular I/O/reversed70, existing reversed81, global-read15, startup53, and startup42 all exited 0, with 0 source1215/runtime41/helper2 audit differences. All Source, actual runtimes, helpers, results, and gates5 are in io-runtime5-preserved. The regular readonly read fix above remains unimplemented. Global/readonly history, remaining failure paths, and phase 3 overall are still PARTIAL.


## Regular readonly read implementation results

The preliminary test for 14 categories also exited 101 for five under cargo test at the permanent location. Creating the W10 → opening echo from existing read_warning and repainting to completion text in the report helper passed all 14 categories and related Engine5/Ex6 targets (readonly-root-red/green.log, readonly-ex-green.log). After standard gates6/2393 Rust tests pass, run the permanent PTY84 pairs preserving the original 70 and the 8 Native groups covering readonly read report/filter and related cases, all on the same Root runtimes. gates6 is running, and this fix remains uncommitted/UNVERIFIED. Global/readonly history/failure path interactions remain open.


## Next preliminary regression for global

global-native-red.rs in /tmp used fixtures from 14 Native categories and ran typed command → Load completion with the current pinned Root rlib. ASCII history displayed /home/fixture/inputAtail and exited 101 on an assertion expecting ~/inputAtail. Root source/runtime were untouched. Next generate the report in ByteText, save the command → opening → completion report echo in existing MessageLine, and pass original bytes and display to GlobalFrame and history/readonly consumers. Replacing only the String with display text would lose original bytes. Implementation is UNVERIFIED and follows completion and preservation of the current 8 readonly Native groups.


## Root acceptance of regular readonly read

Standard gates6 passed all 10 commands with 2393 Rust tests, 0 failed and 0 ignored. All 8 io-runtime6 groups (permanent84, existing reversed81, global read15, readonly read report/filter, file readonly, startup53/42) exited 0, with 0 source1217/runtime41/helper2 audit differences. All Source, actual runtimes, helpers, results, and gates6 are in io-runtime6-preserved, and supervisor exit was confirmed. The warning cache fix for regular readonly read is accepted. Remaining consumers such as global stay open.


## Ownership boundaries for global/readonly history

Own GlobalFrame history and file reports and HistoryReport before/extra in MessageLine. Readonly MessageLines update typed lines and legacy String slice API projections in the same constructor/push, preserving the existing API return type. View uses display and paged output retains original message_lines bytes. More setting changes retain ownership information. File opening uses command or W10 as the background, and later print also updates the frame echo used for the next read. Read replaces the final Print line, treating it separately from regular history messages.

```mermaid
flowchart LR
  P[Original Path bytes] --> R[HOME-shortened ByteText report]
  R --> E[Physical echo from command/W10/print]
  E --> M[MessageLine original bytes and display]
  M --> G[GlobalFrame]
  G --> H[HistoryReport before/extra]
  G --> O[HistoryOutput and More]
  H --> D[Readonly ownership adapter]
  D --> V[View display]
  D --> S[Legacy String slice API]
  O --> V
```

Failure, cancellation, and stale requests retain existing ID boundaries. No new external I/O or parser changes. The old String file width helper was removed after its only consumer migrated. Isolated 1669/1670 tests and Native28→56→9 runtimes were accepted individually, and 15 files were applied to Root. Full Root acceptance is UNVERIFIED. After gates7/2396 Rust tests, verify permanent149 and existing global pager/readonly/history/startup on the same runtimes. Remaining failure paths/wrapping/flags/all producer interactions and the M3 parent are still PARTIAL.


## Next DOS flags and wrapped readonly

All data and related observations matched in 4 DOS global/readonly/diagnostic pairs, but only read_report lacked [dos]. After confirming a preliminary test, the minimal fix to clone and share the regular report's original ByteText passed 1671 isolated tests and 4 Native pairs. It has yet to reach Root and does not count toward the ongoing Root permanent149/2396 Rust comparison.

For wrapped readonly, we reproduced 3 differences where ACK disappeared after W10 and the file report. The candidate cause is that finish_wrapped_command_line runs while pending_readonly is active, and mark_wrapped_file_read examines only pending_load and drops the scroll. The next T1 fix verifies retaining existing scroll during ReadonlyIntent::ReadFile, passing the pre-edit background and typed caption for successful read into existing HistoryOutput, and using command_line_scroll and reuse_read_screen to own ACK/text. Add no new renderer, empty diagnostic sentinel, or duplicate flag. Regular wrapped reads still have no ACK. Full screens in 6 Native pairs can falsify the assumption. Interactions with cancel/error/bar/range confirmation remain UNVERIFIED.

```mermaid
stateDiagram-v2
  [*] --> WrappedCommand
  WrappedCommand --> ReadonlyWait: Hold ReadFile and retain scroll
  ReadonlyWait --> Load: Warning completes for owned ID
  Load --> Report: Own pre-edit screen and caption on success
  Report --> Ack: Existing HistoryOutput
  Ack --> Normal: Redraw new text on Enter
  ReadonlyWait --> Cancel: Existing cancellation and stale ID rules
  Load --> Error: Existing failure rules
```


## Root acceptance of global and next isolated results

Root gates7 passed all 10 commands with 2396 Rust tests, 0 failed and 0 ignored. All 15 Native groups, including permanent149 and existing global pager/readonly/history/startup, exited 0, with 0 source1223/runtime41/helper2 audit differences. All Source, runtimes, helpers, and results are in io-runtime7-preserved. Global/readonly history, reads with diagnostics, and alternating print changes are accepted.

Wrapped readonly exited 101 at the preliminary scroll preservation assertion. Fixing preservation alone exited 101 for missing ACK. Passing pre-edit background and typed caption/command scroll to existing HistoryOutput passed the same 6 conditions. All 5 isolated commands, 1672 Rust tests, and 6 Native pairs also passed and were preserved. Next integrate with the DOS4 success into Root and verify 2398 Rust tests/permanent159 and related cases for acceptance. Isolated successes pending integration do not count toward current full Root acceptance. Cancellation/failure/bar/range confirmation/other flags/all raw display interactions and the M3 parent remain open.


## Startup line count control and Root integration

Startup's additional line count is special, so we ran Native Ex/TTY controls before switching back to the shared report. Regular and diagnostic reads of % both reported 5L and had 6 lines of text. The same test on old Root reported 3L only after a diagnostic and exited 101. The isolated implementation using shared ByteText passed with 5L. Keep existing startup additional line counts and resolve the missing counter from the duplicated special report by sharing it. Keep the initial errored literal payload:s control separate from the diagnostic control for %.

Applied 9 files for DOS/wrapping/startup line counts to Root. Root's 2399 Rust tests, 8 Native groups including permanent159, and final preservation are UNVERIFIED. Verify in order gates8 → io-runtime8 → preserve-io8. Next investigate unverified cancellation/failure/bar/range interactions and other producers/display conditions. The M3 parent and overall goal remain open.


## Root acceptance of DOS/wrapping/startup line counts

Root gates8 passed all 10 commands with 2399 Rust tests, 0 failed and 0 ignored. All 8 Native groups including permanent159 exited 0, with 0 source1229/runtime41/helper2 audit differences. All Source, actual runtimes, helpers, and results are in io-runtime8-preserved. Cancellation/failure/other continuations, all raw display interactions, and the M3 parent remain open.

The next bar continuation reproduced 3 Native differences where set number took effect but only the file report disappeared. Pass non-range I/O continuations owned by current file_message_echo to the existing retaining_output entry point. A report from another producer replaces it under existing ownership rules. Range uses its dedicated collector and deferred redisplay without duplicate retention. The 6 new and 11 existing conditions and related cases passed isolated tests, and checks7 passed 5 commands and 1674 Rust tests. Native6 pairs with actual Main, verification of other continuations, and Root integration are UNVERIFIED.
