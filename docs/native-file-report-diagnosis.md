# Where file reports lose original bytes

The fixes for startup/edit and startup continuation/printf are integrated into Root, and a regression drove the fix for file reporting after diagnostics. Full Root verification is running. read/write/range/global/readonly and similar paths remain open. This existing defect is independent of filename syntax and does not become a new known difference or an item awaiting human verification.

## Observations

`/tmp/rust-vim-native-filename-syntax-1216ac8/main-pty.json` contains 20 Main/Native pairs for 5 inputs × write/edit/shell/pattern. Original Source, saved content, targets, actual child argv/TTY, exit, and terminal restoration matched in all 20. The full screen and cursor matched in 16 pairs, with initial footer differences only for pattern surrogate/above/five/six. All 20 after-command/after-edit screens matched.

| Startup name suffix | Name in Native initial footer | Root |
| --- | --- | --- |
| ED A0 80 | `input<d800>` | `input` plus U+FFFD × 3 |
| F4 90 80 80 | `input` plus U+FFFD × 1 | U+FFFD × 4 |
| F8 88 80 80 80 | `input` | U+FFFD×5 |
| FD BF BF BF BF BF | `input` | U+FFFD×6 |

We saved the original helper, all 20 results, and logs in Main-first and confirmed unchanged SHA/attributes for Native/Main/decoder/helper. With `startup-label-baseline.py/json/log`, we also ran the same 4 startups on the old Main from the text replacement stage. For each implementation (Native, old Root, and the subsequent filename implementation), the initial screens matched its own earlier captures. The defect predates the filename syntax API and new Regex fix.

## Cause and scope

```mermaid
flowchart LR
  A[PathBuf with original OS bytes] --> B[Shorten HOME prefix]
  B --> C[Convert to String with Path::display]
  C -->|Original bytes lost here| D[Format filename and flags/count]
  D --> E[TextCursorMessage]
  E --> F[View status rendering]
```

`file_report_name` in `crates/rv-engine/src/loading/startup_read.rs:153` stringifies both the tail when shortening HOME and the regular path with `Path::display`. The startup/edit report at `loading.rs:939` embeds this name in a `String`, and `loading.rs:1154` passes it to `show_file_read_report`. Building message bytes there cannot recover the original invalid UTF8. HOME shortening itself is a Path prefix operation and can preserve original bytes.

The same helper is called by read, write, and startup insert/put/substitute. The saved `file_read_report` and Root's `config/startup.rs:147` also receive strings, so changing only the displayed startup text would leave the loss in other consumers and later continuations.

## Decisions needed before implementation

- Own the filename and full report in original bytes, using existing MessageLine/ByteText. Keep PathBuf and actual I/O names intact for display.
- Distinguish screen rendering from printf before termcap. Use Native file report callers and supplemental observations to determine where to reuse the Native formatter/echo introduced for text replacement.
- Preserve HOME shortening, left truncation of long names, flags/count, ACK/More, stale I/O, warning precedence, and retrieving/clearing reports. Even if the existing public String wrapper stays, Root's actual consumers use original bytes.
- Add Native oracles for standalone FF, overlong A/NUL, control/mark/Arabic, width boundaries, read/write/edit, and configuration printf/delayed load. Make the 4 initial differences preliminary tests and retain the original file report/I/O/PTY regressions.

This diagnosis leaves the design and fix open. Next read upstream file reporting and existing MessageLine continuations, decide how to own the full typed report and cache its display, and implement. Exclude the 4 Main20 differences from successes and leave full actual Main filename syntax acceptance open.

## Supplemental observations

- All 42 startup cases and the original Main20 matched Native. Isolated implementation passed the standard 2388 and Native2's 11 existing groups. Native3 also matched all 53 after changing the permanent 53 observer from str(source).encode to os.fsencode, with 0 source/runtime/helper audit differences. The 41 actual runtimes were identical in Native2/3. Evidence is in /tmp/rust-vim-native-file-report-ecc2e98/native2-preserved and native3-preserved.
- The branch after diagnostics still converted editor.message() back to String. The new startup_raw_report.rs exited 101 with FF displaying as � versus Native <ff> both in Root and immediately after bringing back phase 2. Preserving message_bytes only when the file report owns the current message, and keeping existing MessageLine newlines for regular diagnostics, passed 7 new inputs and the existing 31 config tests. Full Root gates3/Native4 acceptance is pending.
- We ran 42 actual pairs with the preserved phase 1 Main for read/write/edit × 14 categories. Original files, independent saves, exit, and TTY matched in all 42, with 17 display differences. These were 14 read/write cases for FF/surrogate/above/five/six/overlong A/NUL and 3 writes for control/C1/Arabic. All states during input, after reports, after movement, and on redraw were preserved. Source conversion to String and non-Native save report rendering remain preliminary failures for phase 3.
