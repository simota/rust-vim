# Decision Record

## 2026-11-05 Initial Specification

The design and checklist reflect the user's decisions. Verification is Linux-only, Lua 5.4 is vendored, Vim 8.2 is pinned, and topline is in M1. Visual mode covers v/V, d/c/y/Esc, and motions. Ctrl-V is out of scope, while Blockwise put is in scope. Revisit when the user changes the specification.

Resolve dependencies when introducing the versions specified in the design. The current skeleton uses only the standard library, and crate scaffolding does not imply that features are implemented.

## M0 Terminal Loop

M0 uses the standard library's mpsc and an input thread to set up a single channel. Timer also feeds into that channel. Preserve this boundary when adding I/O workers, and introduce tokio only within the executable if needed. The temporary standalone `q` exit was replaced with `:q` because it conflicted with macro recording in Normal mode. Full Ex parsing is scheduled for M3.

## M0 Differential Baseline and Initial State

Docker pins the source archive for Vim tag v8.2.3995 to SHA-256 `0ee1c1dd0269939e67a9904174b4f6cc8c1767c415ceb7a836c17a2db5185adb`. The host uses Ubuntu's 8.2.3995 with additional patches. M0 compares 3 cases covering initial text and Escape, with editing coverage added in M1/M2. Register comparisons check the contents and types of unnamed, numbered, small-delete, and named registers. M2 extends coverage to clipboard and read-only registers.

M0 establishes only the Buffer ownership boundary needed to observe state. It currently supports initialization and reads, with no mutation API. M1 introduces ropey and Buffer::apply. serde_json remains a dev dependency of the differential driver only.

## M1 Transaction Coordinates and Validation

Apply the Edits in a Transaction in their listed order. Each range is a UTF-8 byte range in the buffer as it exists after applying the preceding Edits. The inverse operation lists the generated Edits in reverse order. The design did not specify how to interpret coordinates across multiple edits, so this rule was made explicit. Use the same order when passing edits to the syntax tree.

Invalid ranges or UTF-8 boundaries indicate an internal caller bug and cause a panic. Applying edits to a cheap rope clone first preserves the original buffer contents and version. A successful apply increments the version by 1, even for an empty transaction. Mark tracking and the undo tree come in later items. Snapshot holds a shared rope clone and version and exposes no mutable access.

## M1 Position Conversion

Positions within a line include the insertion point immediately before the LF itself. Reject coordinates past the LF that overlap the following line. Treat CR as an ordinary character and remove only the LF before segmenting the line into graphemes. byte/char/Pos conversions return None for invalid positions. Conversion to a grapheme position accepts only boundaries. floor_pos adjusts arbitrary input down to the preceding grapheme boundary within the line.

Pos also represents the end-of-line insertion point in Insert mode. Limiting the Normal mode cursor to the last grapheme at the end of a line comes with motion implementation. The engine's cursor field is a private Pos, and settings go through floor_pos.

## M1 Observed Insert Mode Defaults

Follow the default backspace behavior of `vim -u NONE -N -n -i NONE` by allowing deletion only up to the Insert mode starting position and the start of the line. In pty observations on `tail`, `A<BS>X<Esc>` produced `tailX`. Starting with an empty buffer, `ia<CR><BS>b<Esc>` produced `a\nb`. The previous unit-test expectation that the newline would be joined was an unverified assumption, so the expectation was corrected using observed behavior as the oracle. The existing in-line and grapheme tests still verify deletion itself, and differential cases were added. When changes to the backspace option are implemented, extend the behavior to honor its setting. (2026-11-30 revision: Implemented `backspace`/`bs` with the same default as Vim 9.1, `indent,eol,start`. Backspace at the start of a line and `<Del>` at the end of a line join lines, and deletion works across the Insert mode starting position or after arrow-key movement. `:set bs=` (`&vi`) restores the pinned Vim 8.2 behavior described above. Numeric values 0–3 and `nostop` follow Vim 9.1's accepted values and can_bs() checks. `indent` currently has no effect because autoindent is unimplemented.)

On a line containing only whitespace, I inserts after the whitespace, as confirmed by a pty differential comparison. Tab is inserted literally with expandtab disabled by default. Rendering with tabstop expansion is a remaining viewport task.

## M1 Desired Column for Basic Motions

Window stores the desired column. Vertical movement retains the original display column even after clamping to the current line's length. $ sets a special desired column that follows the end of the line. Horizontal movement updates the desired column, and explicitly setting the cursor clears it. Use the default Tab width of 8 and unicode-width 0.2.3. A destination inside a full-width character selects the start of its grapheme. Confirmed with 113 Vim differential cases. Motion destinations are calculated by pure functions that read Buffer, and Editor applies the returned positions.

M1 uses temporary state for 1 pending prefix for gg, to be incorporated into M2's grammar parser. Counts and w/b/e were unimplemented at this point.

## M1 Word Motions

The default character classes use the interval tables in utf_class_buf and emoji_all from pinned Vim v8.2.3995. The source and license are recorded in docs/third-party.md. For Latin1, the default iskeyword treats letters, digits, underscore, and 192–255 as word characters. Support for changes through iskeyword comes with M3 option implementation.

w/b stop on empty logical lines, and e skips them. Walker holds graphemes and classes for each line and reads an adjacent line only when needed. It scans without assembling the entire text.

## M1 Operation Types for Mark Updates

In Vim 8.2 pty observations, `lmaiX<Esc>` and `lma0x` kept mark a at column 2, and `jmaOnew<Esc>` moved the mark to line 3. `llma0i<CR><Esc>` kept the mark on the same line at column 3. A byte-range replacement alone therefore cannot tell whether inserting a newline at the same position was character input or a line insertion.

Transaction gains MarkPolicy. Text preserves the column on the same line, and Linewise tracks linewise insertions and deletions. o/O pass Linewise. Buffer stores marks as Pos and adjusts them to valid cursor boundaries when jumping to them, since Vim mark columns can exceed the line length after an edit.

Column handling when joining lines and deletion of the entire last line were left as M1 tasks at this point. Both were implemented and verified in the later “M1 Mark Tracking Boundaries” section. Mark restoration during undo will be implemented and differentially tested with the M2 undo tree.

## M1 Wrapping and Narrow Terminals

Rendering starts at Window::topline and stops scanning graphemes once it reaches the screen height. Tabs expand to spaces at 8-column intervals based on the logical line's display column, which carries over after wrapping. ASCII control characters use ^ notation. Frame contains no literal control characters such as Escape. A width-0 grapheme at the start of a line is rendered with a space to make it visible.

A terminal of width 1 cannot fit a 2-cell character, so rendering displays each full-width character as a 1-cell > and advances. This display behavior avoids an infinite wrapping loop and preserves the buffer contents. An Insert mode insertion point exactly at the right edge uses the next screen row. Automatic topline updates and scrolling within a long logical line are separate remaining tasks.

## M1 Scroll Position Tracking

Window holds top_screen_row (the number of skipped screen rows in the first logical line) alongside topline. topline alone cannot make a cursor at the end of a single line taller than the screen visible. ensure_cursor_visible updates the position before display, keeping render read-only. The main loop calls it after processing the input batch, immediately before render.

Wrap measurement and rendering use the same draw_line code to avoid discrepancies from Tabs and full-width markers. The running screen row total is held in usize. u16 is used only when converting to actual terminal coordinates. A jump to a distant logical line makes that line the first visible one, avoiding a scan of all off-screen lines. Verification checks that the logical cursor always stays within the visible area. Exact agreement with Vim's display position is outside the goal.

## M1 File Encoding and Line Ending Conversion

Put decode/encode in the executable crate's fileio module, with no filesystem access. Use the specified encoding_rs 0.8.44. Try decoding without replacement in the order UTF-8→CP932→EUC-JP. If all attempts fail, map each byte to the Latin1 character at the same code point. Latin1 uses this direct mapping rather than encoding_rs's Windows-1252 behavior. Data valid as both CP932 and EUC-JP uses CP932, following the specified order.

Store the UTF-8 BOM and presence of a final newline separately as metadata, and remove exactly 1 final LF from the internal text. Use Dos if every LF is preceded by CR and Unix otherwise. A Vim 8.2 pty confirmed that files with only CR and files with mixed line endings are preserved as Unix. The type also supports Mac output, while autodetection follows the Linux Vim default of unix,dos.

For an empty file, endofline is false because it records whether a final LF physically exists. Vim's empty-buffer option value is true, even though the empty file itself contains no LF. The handling of future set eol and empty-buffer saves will be verified during engine integration. Characters that cannot be re-encoded cause an error. If decoding fails to round-trip to the original bytes, set roundtrip_warning at decode time. Warning display and overwrite control through w! are still pending integration.

## M1 Load Requests and Queued Input

Move FileOptions/Encoding/FileFormat/FileMeta/Loaded/IoError into neutral types in rv-core and keep encoding_rs and file I/O within the executable. The engine tracks load requests by RequestId and ignores stale FileLoaded events. Keys entered during loading are queued and applied in order to the loaded buffer on success or the existing buffer on failure.

Pass the first path from the startup arguments to the LoadFile worker. For an existing file, compare metadata from the open handle before and after reading and return an error if it differs. Treat NotFound as a new file and return empty text, the default format, and no meta. Display other errors on screen. Editor stores each Buffer's path, format, mtime and size, and round-trip warning in state keyed by BufferId. Save-time checks and w! control come later.

## M1 Atomic Save Stages

Resolve symlinks at the save destination, write encoded data to a NamedTempFile in the same directory, then fsync the data, inherit existing permissions, fsync again, rename, and fsync the parent directory. New files start with tempfile's 0600 permissions. If a previously absent path is created before the save, treat that as an external change. Check for external changes before preparing the save and immediately before rename. Only force skips the checks.

Hooks cover 6 points in the save sequence. Drop cleans up the temporary file on error injection. With SIGKILL, a leftover temporary file is acceptable, but verification requires the destination to contain either the complete old contents or the complete new contents. A sync error after rename can occur when the new contents are already visible, so an error return does not guarantee restoration of the old contents.

Atomic replacement initially rejected hard-linked files because it breaks the link relationship. The later “M1 Direct Writes with Backups” section implements saving while preserving the inode and a fallback for when a temporary file cannot be created in the directory. This was incomplete at that point because SIGKILL during a direct write cannot guarantee the destination path contains complete old or new contents. The later “M1 Interrupted Save Recovery and Data Preservation” section implements and verifies the design's retention of a complete, synced copy of the original data and recovery to the same inode.

## M1 Save Requests and Unsaved Changes

SaveFile holds a Snapshot and WriteOptions from request time, and the worker returns FileSaved. The engine checks the request ID and saved version and records only the saved version as clean. Editing can continue during a save, but another save request waits for completion. wq quits only if the save succeeds and no edits were made afterward. q refuses when changes exist, and q! explicitly discards them.

In addition to w/w!/q, the temporary M1 entry point supports wq/wq! and filename arguments needed for final pty verification. M3 replaces it with the full Ex parser. Using w to write an existing named buffer under another name preserves the original filename and modified state, as observed in Vim. The first w from an unnamed buffer associates a name after success. Checks for different spellings of paths that resolve to the same file will get additional verification during full Ex integration.

In observations of Vim, an unedited empty buffer saved as 0 bytes, an empty buffer after iX<Esc>x saved as 1 LF, and a file originally containing 1 LF saved as 1 LF. Set endofline to false on the save request only when the buffer is new, unedited, and empty, while keeping the buffer's default option value. Existing text loaded without a final newline retains that state as specified in the design.

## M1 Terminal Escape Timeout and Alt

Unresolved terminal input uses Event::TerminalKey. Resolved input from scripts, tests, and similar sources uses the existing Event::Key. TerminalKey(Escape) returns SetTimer and delays the mode change. A character, Enter, Tab, or Backspace before the deadline is classified as Alt, and after the deadline Escape is resolved. Input that crossterm has already marked with Alt is normalized to the same Key::Alt. Alt still has no default action and is kept distinct from ordinary keys. Alt mappings are covered in M3.

Based on the Vim 8.2 observation [ttimeoutlen, timeoutlen, ttimeout]=[-1,1000,0], an unset ttimeoutlen follows timeoutlen (default 1000ms). APIs set a positive ttimeoutlen and revert to timeoutlen. Hooking this up to :set remains an M3 task. Waiting is delegated to the executable's timer worker. Editor::handle performs neither I/O nor sleep. Each timer has a distinct ID, and stale Timer notifications are ignored after resolution or replacement.

## M1 Direct Writes with Backups

Write existing files with hard links directly to the original inode. Also fall back to a direct write to the existing file when creating a temporary file in the same directory returns PermissionDenied/ReadOnlyFilesystem. Report other errors and failures to create new files as they are so unrelated errors remain visible.

The backup is stored in a 0700 directory called `.rust-vim-backup-*`, which contains an independent copy named `original` and a `target` file recording the absolute restore path as raw Linux bytes. Create the backup under the save destination's parent, or in the system temporary directory (honoring TMPDIR) if that fails. After calling fsync on the 2 files, the backup directory, and its parent, recheck mtime/size and inode before truncate. Fault injection is available every 64 KiB during the write. After fsync, remove the backup and sync the parent. A successful save leaves no backup.

On an ordinary error, restore from backup to the same inode and fsync. If restoration also fails, retain the backup and include its location in the error. SIGKILL prevents Drop from running, so the synced old contents and restore target remain on disk. Detection and restoration were DEFERRED at this point, but the parts needed for safe saving were moved forward to M1 and implemented (see below). The M4 journal for unsaved edits remains a separate item.

Container root can bypass directory write permissions, so run the entire permissions-related fault injection test in a child process with UID/GID 65534. Keep the permission checks and expected results intact.

## M1 Mark Tracking Boundaries

In Vim 8.2 pty observations, a multiline characterwise deletion invalidates marks on intermediate lines and moves marks on the final line of the range to the first line by adding the starting column to their columns. A line join adjusts columns for removed indentation and added spaces. Marks within the removed indentation are clamped to the join point. A Join policy was therefore added alongside Text, with 1 Join Edit limited to 2 adjacent lines. Apply joins in sequence when joining multiple lines so each mark retains its original position within the text.

For line operations, explicitly pass `{ at, deleted, inserted }` to Linewise. Byte ranges alone cannot distinguish insertion before or after an empty line, or deletion of the final empty line from deletion of the preceding line. o/O specify current line+1/current line, respectively. A line operation updates marks 1 time per Transaction, so deleting the same range through multiple Edits does not move marks twice. If the specified line range or count is inconsistent with the edited result, panic and preserve the contents, marks, and version.

The differential harness uses Buffer's internal text as the initial value. When passed as a file to Vim, the final LF is separated into format metadata, which had caused the loss of 1 trailing empty logical line. Use separate representations for internal text and Vim input files, appending 1 terminating LF to nonempty initial values for Vim. Keep an empty buffer at 0 bytes. A file containing 1 LF differs in Vim's empty state and in how dd invalidates marks. Future M2 empty-line deletion verification will also cover this state produced by a real file. Mark initialization was consolidated in 1 -c argument so 26 marks can be set without exceeding Vim's limit of 10 -c arguments.

Added mark-driver to measure only the core update policy, along with 63 pty comparisons. They check contents and all named marks for J/gJ/3J, multiline characterwise deletion, deletion of ordinary/last/empty/all lines, and insertion at various positions. User-facing J/dd/Visual grammar, registers, and undo remain M2 verification tasks outside this adapter.

## M1 Performance Measurement Scope

Criterion 0.5.1 was pinned as a development dependency. The design specified no version. Disable default-features and enable only cargo_bench_support to avoid graphing and parallel statistics dependencies. The normal executable does not include it.

Measure the actual release executable using the Python standard library's pty. Detect rendering completion in the pty by observing the cursor display and flush at the end of rv-tui's draw. Criterion averages alone cannot verify p99, so use a separate gate with at least 100 raw measurements for each case. The fixed conditions are multiline ASCII/Unicode and a single 100 MB line, with input at the beginning/end. Keep failing conditions in the measurements. Details and the initial raw data are stored in performance.md/performance-baseline.json.

In the initial diagnosis, the measurement tool's exit handler waited only for the first frame with Escape still pending, sent :q! while in Insert mode, and timed out. It was fixed to wait for the frame after the default timer resolves Escape. All conditions, normal exit, and termios restoration were verified. Input at the end of a single line takes about 11 seconds, exceeding the target. Verifying the Criterion setup and running a few diagnostic measurements do not satisfy the performance gate. Next, isolate and optimize copying and scanning.

## M1 Long-Line Access Design

A whole-line cache would need to rebuild 100 MB on every edit and would miss the target even for input at the beginning. Keep the existing String API for callers that explicitly need ownership, and add a borrowed Line. Hide ropey's RopeSlice in a private field and expose only length, character, chunk, and grapheme access. Supply neighboring chunks as needed to unicode-segmentation's GraphemeCursor to determine graphemes. Use Cow::Borrowed for graphemes within a chunk and Cow::Owned only for the 1 grapheme that crosses a boundary.

Position conversion and forward/backward grapheme traversal access the area near the relevant position without converting the entire line to a String. For flags, ZWJ, and other cases where Unicode rules require preceding context, scan back as far as needed. A fixed byte count would only approximate the boundary. To isolate the effects of each change, verify core/engine first, then implement the index for display width and wrap positions in view. The overall performance gate remains open until the latter is finished.

## M1 Index for Display Positions Within a Line

rv-view's Renderer owns the index, keeping rendering-only types out of Frame and Editor. Retain the existing scan function and compare its rendered output with the cached version, using the same glyph rendering code. Reuse Renderer in the main loop.

core provides an API to determine in O(1) whether Snapshots share text and provides the start position of the change associated with the Snapshot immediately before the last edit. For a known previous version, reuse everything before the grapheme immediately preceding the change and invalidate subsequent lines. Invalidate the entire index when the width changes, the document is replaced, or multiple Transactions without an intervening render break version continuity. The index stores checkpoints at fixed byte intervals, with the byte position, screen row, display column, and logical column for Tabs. Short lines are not cached. The first query for a distant position requires building the index, which is reused to render subsequent input.

## M1 Interrupted Save Recovery and Data Preservation

The design explicitly specifies direct writes with backups to preserve links. Extending the requirement that “the original file remains intact” to require the destination path to always appear atomic conflicts with direct writes. Earlier progress records left this added interpretation unresolved. To fulfill the design goal of preserving the original data, verify that the direct path keeps the complete original bytes in a synced backup and can restore them to the same inode after forced termination. The original instructions, numeric targets, and minimum test counts remain in effect. Keep both the normal tests for complete old/new contents and the tests that show the direct path can leave partial contents. Also verify complete data retention and restoration at every stage of saving and recovery. Document these distinct guarantees and reserve the term atomic save for the atomic path.

Create the ready record atomically after syncing data and directories, then remove it after the destination fsync completes and before cleanup. Check owner, 0700 permissions, file type, and inode, and verify the original data's integrity by length and FNV-1a. Use an exclusive lock to detect active use. Use the standard library with no new dependencies. For the old format, report the location of the original data and prevent overwriting without applying recovery automatically. Record the specification and verification scope in recovery.md.

Loaded can carry RecoveryInfo. Startup loading returns the complete pre-save data and treats the target as unsaved. The temporary :recover issues RecoverFile and completes on FileSaved. Only the executable's worker performs I/O. Recovery writes the raw data from the buffer's initial version 0. Additional edits before or after recovery are never marked clean, and the round-trip warning remains. An issue with dismissing the message and returning the cursor to the text on the next key after recovery was also fixed using a regression test written first and a real pty.

## 2026-11-06 M2 Single Input Queue and Parsing

Replace the separate queue for keys awaiting a file load and Normal mode's pending_g with a shared QueuedKey VecDeque and Parser for all input. Event::Key and resolved terminal timeouts use Typed. Event::Input keeps the supplied source/remap. Prepending input does not recursively invoke processing. The next drain interprets it using the current mode. Mapping, macro, and Script expansion and use of source for undo boundaries come later in M2/M5.

Pinned Vim v8.2.3995 src/normal.c (643–649, 718–721) confirms that appending count digits and multiplying counts before and after an operator saturate at 999,999,999. Keep the design's Option<u32> type. Use saturating arithmetic for digit appends and compute products as u64 before capping them. Distinguish omitted None from explicit Some(1). The public parser returns Command data without executing edits.

A new Vim differential test showed that 2$ on the last line leaves the cursor in place. src/normal.c::nv_dollar and src/edit.c::cursor_down confirmed the cause: positive line movement fails on the last line, but the desired column remains MAXCOL. A regression test and differential fixture capture that k still moves to the end of the line after failed 2$ and j.

Implement parsing and execution separately for operators, text objects, named registers, put/repeat, and counted Insert. Record pending execution work under DEFERRED in input.rs and show an unimplemented message. Close only the 3 input queue and parsing checklist items. The editing example for count multiplication and the M2 exit criteria remain open. The full Ex grammar and count-derived ranges are scheduled for M3. Revisit when connecting these execution layers or when new Vim differential evidence contradicts the current behavior.

## 2026-11-06 M2 Linewise Editing and Typed Registers

Internal storage moved from pairs of strings for register contents and type to a single map of Register{text,kind}. The existing registers() derives the string format on demand for differential comparisons and observation. Execution uses the borrowing register(). Unset and empty Charwise are distinct. Linewise text must end in LF and is normalized by set_register. The Blockwise type now includes width, with put and append still DEFERRED.

Vim's src/register.c::get_yank_register/shift_delete_registers/op_yank/finish_write_reg, src/ops.c::op_delete, and pty observations support storing the unnamed register as an alias of the destination register. Default yanks go to 0, default small deletes to -, and line deletes to 1, shifting 1–9. A named small delete leaves - alone, and a named line delete updates numbered history as well. A delete that appends through an uppercase register name leaves the unnamed register pointing to the named append destination. An explicit small delete to the unnamed register goes to 0 and leaves - unchanged. Setting a named register through set_register preserves the unnamed register's alias target, and updates to its target's contents are visible through the alias.

Counts for dd/cc/yy follow cursor_down(count-1) in Vim's src/normal.c::nv_lineop. A count of 2 or more fails on the last line, and even cc stays out of Insert mode. From any earlier line, an excessive count is clamped to the end. On an empty buffer, dd makes no changes and yy stores an empty line as Linewise.

cc keeps the first line, truncates its text, and deletes subsequent selected lines. Apply MarkPolicy::Linewise with at=first+1/deleted=count-1 to preserve marks on the first line. dd invalidates marks on the selected lines. A linewise put passes the number of inserted lines to the same MarkPolicy. A characterwise put uses Text and places the cursor on the first inserted character if the text contains a newline, or the last inserted character if it spans only 1 line, subject to Normal mode's end-of-line limit. Each change uses 1 Transaction, and yanking leaves both version and cursor intact.

The differential harness now sets initial register values through setreg. Vim gets escaped strings and types through -c, and the engine gets them through JSON and set_register. Keys are still sent individually through the pty. The same setup will be used to verify Blockwise put later. Revisit when new Vim differential evidence contradicts the current behavior or when implementing Blockwise/clipboard or motion ranges.

## 2026-11-06 M2 Motion Ranges and Operators

Normalize the MotionResult range in position order. Exclusive uses a half-open range, Inclusive includes the end grapheme, and Linewise includes the end line. Exclusive allows byte=len at the end of a line. The public resolve_operator_motion is a pure function that leaves the buffer untouched, and this layer decides Vim's exceptions for combinations with an operator. The execution layer delegates linewise operations to the existing operate_line_range. For characterwise operations it builds a Transaction by collecting only the selection from borrowed line chunks, avoiding whole-text String conversion to extract the range.

Following pinned Vim's src/normal.c::nv_wordcmd and src/textobject.c::fwd_word/end_word, cw stops at the end of the current word only on the first iteration when it starts on non-whitespace. Unlike a normal ce, it cannot advance to the next word even when already at the end of a word. The ordinary w destination is not used directly for the deletion range. The final count stops at the end of the current line, while earlier counts may cross a newline. The design's wdw example had an incorrect output and was corrected to leave 1 space after foo, matching the pty observation and test.

Apply the start-of-line endpoint rules in src/ops.c::do_pending_operator/op_delete. When a multiline Exclusive range ends at the start of a line, shorten it to the end of the previous line. Make it Linewise if the start position is at or before the first non-whitespace. Also convert a multiline delete to Linewise when the portions left before and after it contain only whitespace. The latter rule does not apply to change operations. A backward yank returns the cursor to the start of the range. Vertical motion uses the existing desired display column or end-of-line target.

src/textobject.c::bck_word returns FAIL if the first backward step is impossible. If scanning a word or whitespace reaches the start, it returns OK even when the count is not exhausted. If it stops on the first empty line and begins the next count there, it returns FAIL but preserves the cursor movement made so far. Separate pty observations and regression tests corrected the initial interpretation and established that l9yb stores a and j2cb fails when the first line is empty. An empty inclusive change records an empty Charwise string if the buffer itself is nonempty. Empty Exclusive changes and empty buffers leave registers untouched.

The lcjX differential case exposed missing support for X, because X becomes a Normal mode deletion to the left after cj fails. The comparison case was retained and parsing X as Delete+Left was added. Remaining Blockwise, text object, undo, and related work stays in its existing stages. Revisit when new Vim differential evidence contradicts the behavior or when connecting range rules for Visual mode or options.

## 2026-11-06 M2 Text Objects

Implemented 6 text objects for Normal mode operators in resolve_text_object and pass MotionResult to the shared operate_range. Ordinary motions still adjust their destination to a grapheme boundary before using the shared range normalization. As an exception, the start inside a quoted string may be at the UTF-8 character boundary immediately after the quote, including any combining character following the quote as content. Buffer::apply validates UTF-8 boundaries, and the Editor cursor always goes through floor_pos, so even after a yank the displayed cursor never lands inside a grapheme.

Word objects follow Vim's current_word and use a borrowed Cursor with a position corresponding to the end-of-line NUL. iw counts words and runs of whitespace separately, and aw includes whitespace with the word. Starting on a word may include the preceding whitespace if there is none after it, excluding indentation at the start of the line. Starting in whitespace includes that whitespace. Even when there are too few matches for the count, return the scan position, clamp it to a Normal mode position, and cancel only the operator.

Quoted text follows the current_quote search. When on a quote, count matching pairs from the beginning of the line. From other positions, determine the range using the quotes before and after the cursor. Prefer trailing whitespace and include leading whitespace when there is none after the quote. Counts of 2i" and higher include the quotes as well. Leading whitespace detection uses Vim's byte-based checks to avoid mistakenly deleting a space with a combining character. Cases with a combining character after the opening quote were checked for d/c/y contents, cursor position, and register.

For brackets, separate current_block's start search from its end search. The opening bracket search ignores quotes. The matching closing bracket search follows the default findmatchlimit rules and skips matched double-quoted strings and ASCII character literals. A line with an odd number of quotes ignores the quotes and also checks for a line-continuation backslash. Exclude indentation before the closing bracket from inner selections, but preserve empty body lines by treating NUL as non-whitespace. Move the cursor to the start of the selection even with empty () or empty quotes.

Quotes and brackets differ in escape handling when a combining character follows a backslash. The initial expectation that a combining character prevents a bracket from being escaped was unverified. Observations showed that brackets are escaped and quotes are not, so the expectation was corrected and the stored string was also asserted. The implementation was not forced to match the test, and no known difference was added. The original references and license were added to third-party.md. Revisit when extending Visual mode or connecting option changes such as quoteescape, or when new Vim differential evidence contradicts the behavior.

## 2026-11-06 M2 Blockwise Put and Appending Across Register Types

Blockwise text is LF-delimited like getreg output, retaining the last LF as an empty block row. Vim's string form of setreg drops the final empty line, so use the array form to set up Blockwise only. The existing Charwise/Linewise setup and full state comparisons still apply. Width calculation references pinned Vim's register.c::do_put and charset.c::win_nolbr_chartabsize/getvcol. Tabs advance to the next 8-column stop from the current display column, control characters use 2 cells, and full-width characters include the continuation marker at the wrap edge. Inserting inside a Tab replaces the original byte with spaces. Inserting inside a full-width or control character leaves the original character after the padding and inserted text.

For block row padding, reproduce do_put's existing behavior of accumulating character widths byte by byte. Each UTF-8 continuation byte counts as 4 cells, and a combining character's first byte counts as 1 cell following utf_char2cells. Here, Tab is 8 cells at column 0. Using display width instead produces differences for counted puts of Japanese text, combining characters, or Tabs, so keep this calculation in a separate padding function from normal display-column calculation. Add trailing padding only when existing characters follow it. Always pad between copies.

Build Edits for existing lines in their pre-change coordinates. Put additions at the end of the buffer first, followed by the other Edits in reverse line order. Use 1 Transaction with MarkPolicy::Text to preserve marks' columns on the same line and preserve subsequent lines. Edits replace only the affected portions. Use checked arithmetic for the repeated size and abort before allocating any line that exceeds i32::MAX, matching do_put's signed int limit. Vim advances the cursor on p and sets modified even when it aborts on the first line, so apply even an empty Transaction. Preserve lines and end-of-line newlines already added before the abort.

Append rules differ between register.c::op_yank and str_to_reg, so a private WriteStyle distinguishes Operator from Prepare. Operator preserves the old type except for Linewise input, which overrides it. Prepare uses the new type and width. Keep a normalized final LF for Linewise distinct from a final empty Blockwise row. Preserve the existing unnamed register alias rules. Ctrl-V selection remains out of scope as specified. Revisit if the Vim baseline changes, tab width/display options are implemented, or new differential evidence contradicts this behavior.

## 2026-11-06 M2 Engine Boundary for Asynchronous Clipboard I/O

External I/O follows the existing request ID/Event/Effect/worker notification flow. Add a pending clipboard read to the drain_input stop conditions, using the shared input queue for both clipboards. Keep only the before/count/target/request ID for pending p/P. Request a read only for explicit +/*, and use the cached value when the unnamed register aliases one of them. On ownership loss, match the last write ID and selection before clearing the value, so stale loss notifications cannot clear a newer value. Handle Resize, timers, and file notifications normally. open_file cancels a pending read. On success, cache the typed Register and pass it to the existing put path. On failure, clear that cache and owner ID, then resume the queue without putting stale data.

Put only successfully stored values from Registers::record into an ordered outbox and convert them to write Effects after executing 1 key. A failed change or a write to the black-hole register emits no external Effect. Accept write completion only once by tracking a set of request IDs. Failure leaves committed edits in place. Keep external completion order separate from key source/remap. set_register remains an API for configuring initial values in places such as the differential harness without performing I/O.

This work covers the engine boundary. The Linux backend is DEFERRED. Leave a TODO in main's unimplemented response and keep the 2 clipboard checklist items open. Sending each I/O operation to an independent worker can reorder ownership, so the backend needs a persistent owner and serialized request dispatch.

Started an isolated Xvfb with -displayfd/-nolisten tcp and observed xclip round-trip UTF-8 separately through PRIMARY/CLIPBOARD. TARGETS included UTF8_STRING and lacked _VIMENC_TEXT. Plain text ownership in xclip alone cannot preserve the blockwise type across applications. Also reviewed arboard's public text API and the locally cached x11rb 0.13.2 source. x11rb is a candidate for the next implementation because it can provide both typed X11 targets and ordinary UTF-8. Verify INCR transfers, ownership loss, and failures/timeouts before integration. The current pinned Vim/Docker build is -clipboard/-X11, so it cannot directly serve as a native clipboard reference. No real desktop clipboard values were read or written. Revisit when implementing the Linux backend or when a clipboard-enabled Vim build supplies contrary evidence.

The same pinned archive was extracted into /tmp/rust-vim-clipboard-reference, and an auxiliary +clipboard/+X11 Vim built successfully. The libxt-dev/libsm-dev/libice-dev headers were extracted only into /tmp and referenced through CPPFLAGS/LDFLAGS. This used apt-get download and dpkg-deb -x without sudo or system installation. configure used --with-features=normal --disable-gui --with-x --disable-xsmp --disable-gpm --disable-nls, and make -j2 succeeded. This makes the next native differential comparisons possible while keeping the default reference Vim.

Native observations of the auxiliary build confirmed that _VIMENC_TEXT is motion byte(0/1/2) + encoding + NUL + text. Blockwise text sent to other applications includes a final LF, which the receiver removes as a line terminator. The width itself is not sent and is inferred from str_to_reg's byte-based width. X/LF/Y/LF gives width 1, Japanese text/LF/combining character/LF gives width 10, and Tab/LF/Y/LF gives width 1. Typed Charwise remains Charwise even with a final LF. Ordinary UTF8_STRING infers Linewise from a final LF. The evidence comes from clip_convert_selection/clip_yank_selection/str_to_reg and 11 native observations. The next backend must distinguish values it owns from values inferred from an external owner and test both typed targets and ordinary UTF-8.

Additional native observations disproved the initial assumption that p rereads external data when the unnamed register aliases +. After +yy, p uses the local Linewise value. When an external xclip takes ownership, p makes no change and the unnamed register is unset. Explicit +p reads NEW and the unnamed alias follows that value. With +dd, the unnamed register points to 1, so p can restore the deleted line even after + loses ownership. This matches do_put's may_get_selection reading only explicit register names and clip_lose_selection/clip_free_selection clearing +/* on ownership loss. The integration test's unverified expectation was corrected to match observations, and a ClipboardLost notification with a request ID was added. The 4 cases involving external ownership changes were observed, bringing auxiliary native observations to 15.

Assertions also passed for the 2 additional cases of external UTF-8 1 MiB and typed CP932 in the same isolated environment, for a total of 17 observations. Backend verification includes ordinary text, large transfers, and conversion based on the encoding label. The I/O boundary can reuse encoding_rs, so encoding conversion needs no new dependency.

Added a native observation that loses ownership, reads the external value NEW, switches the external owner to None, and executes +p again. On read failure, the text remains intact and both + and its unnamed alias become unset (18 observations in total). This agrees with clip_get_selection calling clip_free_selection before reading externally. The original behavior kept the cache on failure, allowing a later unnamed p to put a stale value. A regression test first reproduced the failure, and the fix clears the cache and owner ID on failure. The previous test had checked only the failing p, so assertions were added for the subsequent unnamed put as well.

## 2026-11-06 M2 Linux X11 Clipboard

Add x11rb 0.13.2 with default-features=false to the executable only. The locally cached source for that version confirmed the connection, property, and event APIs. A general-purpose text wrapper alone cannot expose Vim's typed targets alongside text, so implement a small X11 selection owner. Use the existing unicode-width 0.2.3 for character width and encoding_rs for conversion at the executable boundary. Keep engine dependencies and Event/Effect responsibilities intact. Own PRIMARY and CLIPBOARD independently.

The ClipboardService worker waits on mpsc until the first request, then processes X11 events and requests serially after connecting. The selection owner window persists, and each read gets a separate window. Destroy that window on completion or timeout so stale SelectionNotify events or INCR chunks cannot mix with a new request. Creating a new atom name each time would leave atoms in the X server, so that approach was rejected. Set the ownership timestamp from PropertyNotify, and on selection loss check the current owner before notifying with the write ID. When self-owned, return the Register as stored, distinct from an externally inferred block width.

_VIMENC_TEXT uses motion byte/encoding/NUL/text, and _VIM_TEXT uses motion byte/text. Blockwise output adds an LF even to the last line. On input remove that 1 LF. Width includes UTF-8 continuation bytes, as in Vim's str_to_reg. Preserve the UTF-8 BOM as a character and map CP932 to encoding_rs::SHIFT_JIS. encoding_rs's decode drops the BOM and rejects the cp932 label, conflicting with native observations, so map the label and call decode_without_bom_handling. Preserve the C1 range of explicit Latin1 without Windows-1252 substitution. Ordinary STRING uses the same bytes as Vim's default UTF-8, and TEXT receives a UTF8_STRING response.

Send INCR in chunks of at most 64 KiB. On receipt, collect only the chunks that arrive instead of trusting the size hint for a full allocation. End transfers that make no progress for 3 seconds in either direction. A reader that destroys its window mid-transfer causes BadWindow, which cancels only that transfer and leaves selection ownership intact. Report other errors as request failures or ownership loss. The next request can reconnect.

Verification connects only to isolated Xvfb and never references the real desktop. The Rust connection to the isolated server reads no authentication file, and external process tests get a nonexistent XAUTHORITY. Configure Docker's pinned Vim with --with-x and provide Xvfb/xclip in CI. Point RV_CLIPBOARD_VIM at the auxiliary host build, preserving the reference binary for ordinary editing comparisons. The 172 native comparisons check all Editor state and the public format. A pty test checks that :wq received during a read saves the value after the put. Revisit if the reference Vim or platform changes, interoperability requires additional formats, or new native differential evidence contradicts the behavior.

## 2026-11-06 M2 Deriving Special Register State

Derive `. : % # /` from the Insert key sequence, last Ex input, search value, BufferId name, and Window alternate ID, without duplicating them in ordinary Registers. Borrow ordinary typed values as before and return a Cow that owns only derived values. Keep the original observation of 38 registers and add a snapshot of the 5 special values. getregtype returns v for special values even when unset. Existing as_deref checks adapt to Cow with the same expected values.

Reviewed pinned Vim's register.c::get_spec_reg/do_put/valid_yank_reg/write_reg_contents_ex and edit.c::stuff_inserted/get_last_insert_save and verified the behavior in a pty. `.` stores raw keys rather than resolved text, using U+0080/k/b for BS and LF for Enter. Even an empty Insert replaces its history, which excludes newlines created by o/O. p/P feed the keys back through i/a and re-record them according to the count. This is separate from ordinary dot repeat. LF in `: / % #` is put as NUL within a single-line fake yank. `:` keeps confirmed nonempty raw input, including errors and whitespace-only input. An empty Enter or Escape leaves it alone.

`#` reads as the alternate name but aliases 0 for operator writes. The old test assumed # was rejected. Native dd/yy/x/dw and the pinned source disproved this, so the case was retained with a corrected expectation. In set_register, / updates search state, and # is a setup API that selects a registered number or exact name. Name-pattern resolution in Vim functions remains for integration with M3 regular expressions/buffer management and M5 function exposure.

Putting names in successful-save metadata cannot represent the name from a failed initial :w or the alternate buffer. Track logical names and numbers separately by BufferId and reuse previously loaded IDs. Among unnamed buffers, reuse only the initial empty one. Reloading the same ID leaves the alternate name intact and preserves the initial /tmp/a spelling even if reopened as /tmp/./a. A stale wq completion after switching buffers does not request exit. Verify these behaviors with tests written first and native differential comparisons.

Of the initial 468 new differential cases, 70 differed (58 LF patterns and 12 reloads of the same name). The existing join(getline) conflated line separators with in-line NUL. Capture arrays of lines from getline and getreg, decoding only in-line NL as NUL before comparison. Restore the trailing LF for ordinary Linewise registers as well. Preserve LF from special getters as is. Keep all comparison targets and cases and check the complete state, including the cursor. The added regression for alternate path spellings failed before the fix and passed when entry preserved the first name. Revisit if the reference Vim changes, when implementing search/Ex/buffer management, or when new native evidence contradicts the behavior.

## 2026-11-06 M2 Core Undo Tree

Build on Buffer::apply and ChangeNotice::inverse and share edit validation between appending and replaying history. Normal apply records an edit in a node only on success. Applying undo/redo creates no history node. Create a new node on the first edit after close_undo_group. Track the selected child of each parent and retain old branches when editing after undo. Change numbers are assigned in creation order. A common ancestor allows navigation to any existing change number. Parent numbers are always lower than their children's numbers, so use that relationship to find the common ancestor. A nonexistent change number even leaves the open group untouched.

Each node holds only forward and inverse Edits, changed line ranges for mark adjustment, the cursor, and named marks to exchange. The design rules out historical copies of the whole text or Rope. Prepending inverse edits to a Vec would copy the entire vector for every 1 keystroke and take quadratic time. Use VecDeque and collect it into a Vec only 1 time, on replay. Keep the notification version monotonically increasing and store the version at which the current history state was created separately as state_version. Recognizing undo to a saved state as unmodified requires engine integration. Key grammar, Typed boundaries, cursor, and save state integration remain for the next work item.

Referenced pinned Vim's undo.c::u_savecommon/u_undoredo/u_undo/u_redo. Restoring every mark wholesale would discard marks created after the change. As in u_undoredo, save current values, adjust line ranges, and restore and exchange only saved nonzero values. The first hypothesis always invalidated marks on changed lines, but the added single-line dd→u→Ctrl-R differential case disproved it. The source's oldsize != newsize condition confirmed that adjustment is skipped when the physical line count stays the same. Deleting all lines leaves an empty buffer with 1 line. Marks invalidated by the original dd are restored by undo and preserved on redo. Reproduced 2 regressions before fixing them and added marks set after changes as a separate Vim differential case. Keep the existing 63 cases and add undo/redo/undo again to each. Revisit at engine integration, when adding time/save-number support to Ex undo, if the reference Vim changes, or when additional differential evidence contradicts the behavior.

## 2026-11-06 M2 Connecting Undo to Input, Cursor, and Save State

After verifying and committing core at 42a1a1f, applied the preliminary code from a separate directory to the main worktree. Input boundaries call close_undo_group in drain_input just before consuming Typed input and only outside Insert mode. Enqueueing and Macro/Mapped/Script input leave the group open. Even a u received while awaiting a clipboard read is handled only after the put completes. A u within an open group during playback limits its count to 1, as in Vim's u_undo. Verify with native observation of :normal! xx2u and integration tests of Typed input and the 3 playback sources. Macro recording/key expansion remains separate work.

The regression tests written first in the main worktree failed on unimplemented keys. Basic integration passed 14 cases, with 1 cursor failure in a Script moving across multiple lines. The first run of 540 ordinary cases had 38 cursor mismatches. Checking start-position selection in normal.c::nv_lineop and ops.c and passing the starting positions for single-line dd/cc, the beginning of the range, and the start of o/O into the Transaction made them all match. The expanded 772 cases showed 27 cursor and 6 register mismatches. Reviewing u_undoredo, op_delete, del_lines, and the motions confirmed that multiline changes first save the undo position when moving to the next line, upward motion inherits Window's desired column, and a saved line that no longer exists is adjusted to the first non-whitespace. Reproduced the failures in 4 tests covering the causes, fixed and checked each one, and matched all 772 cases.

The 6 register mismatches came from an existing gap: XY after a failed 2cc on the last line becomes Normal input, and Y line yanking was unsupported. G$2ccXY reproduced the mismatch without undo. Kept the corpus and minimally connected Y parsing to the existing line yank. Native lY/2Y/G2Y observations also confirmed cancellation when the count fails and preservation of the cursor.

Inferring the final replay direction only from change number order leaves x$iXY<Esc>u0xg- at column 7, whereas native Vim ends at column 5. Restoring the old branch ends in redo, so return each transition via HistoryChange. Further, running Gxxggxxu as Script restores the first changed line instead of the saved cursor's line 3. core selects a candidate from the existing changed line range and saved position, and the engine applies line existence, saved column, first non-whitespace, and Normal mode end-of-line rules. Retain the forward/inverse changes in ChangeNotice and the Transaction cursor information, with Vim restoration metadata in HistoryChange. Fixed the failures reproduced first for branch switching and multiline Script, and all 18 integration tests passed.

Reusing the rendering version for clean-state checks marks the buffer modified even after undo returns to saved contents. Store state_version in PendingSave while preserving worker version checks, and use state_version only to judge contents after a successful save. An integration test confirmed that undo during an asynchronous save and redo after completion returns to clean. The notification version also increases when undoing to the initial empty state, so state_version is also used in 2 places: newline suppression on empty writes and unnamed buffer reuse. Native Vim saves 0 byte for iX<Esc>u→:w path in a new unnamed buffer, then reuses buffer number 1 for :e path. The 2 tests written first failed and passed after integration. In observations of :e, the alternate number also became the buffer's own ID 1. M3's :e must distinguish that behavior from startup open_file. The eventual Ex :e command remains future work.

The differential harness gained a path to prepare Script key sequences as normal! in Vim's -c. Encode control characters with nr2char expressions to keep them distinct from Ctrl-R and Escape during Ex command entry. Preserve the default Typed path, complete state, and existing corpus. All 809 cases matched, covering 773 Typed and 36 Script cases. A pty test reproduced the executable's missing Ctrl-R delivery and a minimal conversion was added. The original pty wait mistook characters separated by CSI for a contiguous string. It now waits for the final character at its position. Send the next key after Escape's default 1-second timeout. All 7 cases passed checks for saved contents, clean :q, and terminal restoration. Revisit when connecting Macro/Mapping/Visual/Ex, if the 10,000 generated M2 cases supply contrary evidence, or if the reference Vim changes.

Additional save evidence showed that state_version==0 and current file metadata alone are insufficient. Saving an empty buffer twice, or saving it after undoing a saved insertion, adds an LF because meta becomes Some after the first save. A file that originally contained 1 LF must retain the LF despite an empty String and state0. Deleting all lines saves 0 byte, while deleting characters leaves an empty line. Buffer/Snapshot now track an empty-buffer state corresponding to Vim's ML_EMPTY, distinct from an ordinary empty string. with_empty_buffer distinguishes them at initialization. apply distinguishes full Linewise deletion from character edits, and each node saves the before and after states for replay. Rewriting encode's final-newline setting or the original FileOptions was rejected because it would lose an LF needed after subsequent input.

The 3 new core tests exited 101 on the undefined API, and the two-save integration test failed with the old behavior. All passed after implementation. Of the 14 executable save differential fixtures, empty-twice failed with empty bytes versus LF bytes on the old binary. All matched after the fix. They cover character/line deletion, insertion and undo after saving, older branches, empty lines, BOM, and CP932. The initial exploratory probe's fixed Escape wait raced Alt detection, and waiting for exit without draining output backed up the PTY. The actual harness waits for Insert/Normal transitions using rendered positions and drains output until exit. The 7 existing undo pty cases now use the same observation method and the same timeout limit. CI before this counterexample passed through 239 Rust/pty checks but ended with SIGTERM during ordinary differential testing and does not count as full CI success. Pin the code with the empty-state fix and rerun full CI.


## M2 Counted Insert and Ordinary Dot Recording

Store a change as a Command and raw Insert key sequence and feed it back into the existing parser as normalized keys. Preserve the multiplied count from parsing and None, overriding them only with an explicit dot count. Follow pinned Vim 8.2.3995's getchar.c::start_redo/start_redo_ins and edit.c::ins_esc. Advance register numbers 1–8. For counted Insert, freeze 1 iteration at the first Escape and feed it back for the remaining repetitions, returning to Normal mode only at the end. Repeating whole-text diffs would lose target and Backspace resolution. o/O prepend Enter to the internal replay and exclude the automatic newline from Insert history.

Insertion through the special register's stuff_inserted is distinct from ordinary dot repeat. ".2p records the expanded raw keys as the next Insert, while internal repetitions for 3i leave the recording unexpanded. An empty Insert updates the change, while a yank or failed target resolution preserves the previous recording. x on an empty line and x with a read-only register update the change and do not replay an older insertion. Clipboard Put is recorded before awaiting I/O so the next dot rereads the value.

The first full-state differential comparison found 34 mismatches. In 33, Insert keys left over from a failed Change became Normal X/Y deletions or yanks. Following pinned Vim's normal.c::clearopbeep → misc1.c::beep_flush → getchar.c::flush_buffers(FLUSH_MINIMAL), discard leading generated input and preserve Typed input. For the remaining read-only dd cursor mismatch, nv_lineop and ops.c::do_pending_operator/op_delete/op_change showed that the register must be rejected after resolving the range. op_delete returns OK, so even a rejected Change enters Insert mode. nv_lineop keeps the column for Yank, and op_delete returns before register validation for an empty Exclusive range. Keep those behaviors distinct from ordinary rejection. Revisit if the baseline changes or new full-state differential evidence contradicts the behavior. Macro recording/expansion and Visual mode are separate subsequent items.


## M2 Raw Macro Keystrokes and Special Keys

Recording macros at Event arrival misses the start of qa…q within 1 Event::Input or after input accumulates during an I/O wait. Follow Vim getchar.c::gotchars and record when acquiring raw input, avoiding a second queue or recorded flag. Consume Typed input from the shared queue and record before mapping resolution or generated input execution. Corrected “before entering the queue” to describe this actual boundary. Future M3 mappings are also resolved afterward. Input sources and undo boundaries continue to work as before.

Observed q recording, s/cl and CR/LF behavior, numbered and unnamed register lookup, and @ failure and recursion in pinned Vim. The first diagnostic run of fewer than 849 cases disproved treating Linewise LF as the same movement as CR and revealed missing unknown-key flush, missing s, and confusion between literal Unicode and special BS. Tests written first reproduced each cause, and after fixes all 872 cases, including more Ex history, newline, and failure cases, matched in full state. In the stored String, special BS appears as U+0080/k/b, so keep the locations and Key values of recorded special keys separately without duplicating the UTF-8 text. Keep Unicode distinct from ASCII controls and match the representation of `.` to edit.c::add_char2buf byte escaping. The set of positions follows overwrite, append, and numbered-register shifts.

@ feeds ordinary register contents back as Macro/remap=true. @@ keeps the register name and rereads it each time. / follows native behavior when get_yank_register falls back to 0. Clipboard use distinguishes Put and Execute in PendingClipboard and selects the post-completion action, reusing the same queue and I/O wait. Stop recursion on failure, but do not introduce a failure for successful operations such as x on an empty line. Vim itself repeats x@a indefinitely on empty text and requires Ctrl-C. The differential driver fails at 10 seconds, matching Vim's capture limit, so a hang cannot pass. Revisit when connecting M3 mappings/Ex or when additional differential evidence contradicts the behavior.

Macro Ex follows ex_getln.c::getcmdline's some_key_typed and tracks whether any command-line input was Typed. Commands made entirely of generated input do not update ':'. Mixed input becomes eligible for history when Typed input is acquired. LF also confirms the command, and Ex errors discard generated input. Empty Ex succeeds as a no-op. Preserve these source and error contracts when moving to the full M3 Ex parser.

Revisiting full CI exposed a regression where flattening Alt into Escape plus a character made playback perform a different action. Expanded the BS-only position set to a mapping from special Key positions to Key values. Keep Char control characters distinct from dedicated Keys as well. Store Ctrl-J as NUL, corresponding to in-line NL in stuff_yank, and store the NUL key as K_ZERO. This internal metadata preserves both the macro's string representation and the types of replayed Keys without changing the public Register type or UTF-8 text.

For interruption of successful recursion with Ctrl-C, Vim interrupted and returned its state, while the current queue could not reach the subsequent Typed Ctrl-C and failed after 10 seconds. Treat this as an unmet M2 exit criterion and add cooperative execution and Ctrl-C interruption. Verify finite playback and stopping on failure in this work, then implement interruption separately in M2. Resolve it before Visual mode and keep M2 open until it is met.

Additional counterevidence showed that putting a recorded register containing BS into the text with p and yanking it back with yy exposes the difference between Vim's raw 0x80 and String's U+0080 in cursor position and playback. Keeping Key positions alone does not preserve a round trip between registers and buffer text. This compatibility work remains open and is not an intentionally known difference. Before M2 passes, reconcile the UTF-8-only core with raw-byte provenance, including saves, undo, and position conversion. The 2 key sequences and a temporary JSON reproduction are recorded in progress.

## M2 Cooperative Playback and Interruption

Return from input queue processing after 256step without imposing an arbitrary failure limit on successfully recurring input. Dispatch ContinueInput Event/Effect through the existing mpsc. Main returns to rendering after a continuation or 64 events. Keep the engine synchronous without adding a clock or threads. Store the original key sequence and count in a segment of the shared deque, supporting lazy repetition when consuming input, flushing failures, or detecting Typed input. Preserve nv_at's ordering in which repetition preparation precedes editing. Reserve virtual preparation ranges in batches of 1,024 copies to avoid unnecessary individual allocations. Regression coverage includes huge counts, original register overwrite, undo after yielding, failure at the tail, physical/recorded Ctrl-C, and asynchronous read cancellation.

Follow pinned Vim's got_int clearing in getchar.c, second vgetc in main.c, and count suppression in edit.c. Interrupt with physical Ctrl-C as a priority, distinct from a recorded key. Native interrupt clearing re-records a physical Ctrl-C as 2 keys in Normal/Insert without adding raw input. CommandLine records 1 key. The synchronous clipboard driver also drives I/O and continuations between keys at 10ms intervals, so recursion cannot block later physical input. If interruption causes FLUSH_INPUT to discard the Ex capture command, resend the same observation command within the existing 10-second limit and preserve the compared state and public wire format. Revisit with additional native differential cases, M3 mappings, or adding interruption for 1 long-running command.

## M2 Distinguishing Raw Bytes from Unicode

Distinguish the original 80/k/b of a recorded BS from literal U+0080/k/b using shared ByteText and a position set in Register, Edit, Buffer, and Snapshot. Keep public editing coordinates in UTF-8 and convert only observable columns to original bytes. The type does not implicitly convert to str. Existing comparisons explicitly observe as_str, and a new regression separately asserts the byte sequence. Inverse Edits also carry provenance, preserving the undo tree structure and differential approach. Display and vertical movement agree on the 4-cell rendering of the same raw byte.

Native Vim allows marks to remain inside UTF-8 sequences or past EOL after edits, so observation must not reject them through the cursor-oriented pos_to_byte. Calculate MarkPolicy using original byte columns and convert back against the text associated with the current or saved mark. Edits still require UTF-8 boundaries. Revisit for Visual marks, more native differential cases, or when passing ByteText to search/LSP.

Native evidence disproved the old test's assumption that typed UTF-8 clipboard values reject FF. Keep the case as an acceptance test asserting round trip to the same wire format, raw FF, and Charwise. Preserve rejection of empty data, invalid motion, and unknown encoding. Use native observations as the oracle for raw UTF-8 byte saves, all 32 EUC-JP C1 values, and preserving SAFE on conversion failure. Correct the differences between WHATWG Shift_JIS/EUC_JP conversions and Vim on Linux at the save boundary. Preserve codec warnings and avoid changing the original file in advance.


## M2 Visual Selection, Repeat, and Observation

Store Visual anchor/kind in Mode, using only Window's position for the cursor. Allow endpoints at EOL and distinguish display and operation positions in the virtual final newline from register text. Observe pinned Vim's direction and partial failures when extending an existing selection with word/quote/paren objects. Keep intermediate anchors even on failure. Quote adjacency checks operate on bytes and distinguish Raw from Unicode. Convert returned positions to internal UTF-8.

Dot prepares a selection from its display cells and line count and feeds d/c and Insert input back into the shared queue. A Visual dot count does not multiply the range. Counted v/V multiplies the last operated selection and inherits its type. Escape alone leaves that memory intact. Native counterexamples determined MAXCOL's signed column handling and the rightmost Tab cell. Preserve Vim-specific behavior without substituting simpler rules.

Derive columns for line selection's <> marks from the selection kind without storing MAXCOL in the positions. Undo exchanges the Visual kind too, but computes [] from changed line ranges without restoring their previous values. For operations deleting the final line, [] can remain beyond the new EOF. Keep cursor and Transaction validation.

Highlight selections with reverse video so they stay visible under NO_COLOR. Apply a partial-grapheme selection to the intersecting cells. Native comparisons retain the added <>[] and all registers, and RV_DIFF_DRIVER pins a copied ELF to avoid mixing binaries if a concurrent cargo test rebuilds examples. Revisit with additional native counterexamples, M3 mappings/Ex, M4 style composition and multiple windows, or measured performance shortfalls.

## Ownership of Special Marks and Previous Context

For uppercase and numbered marks, Editor resolves the name to a BufferId and uses existing Buffer tracking for coordinates. Store the previous context in 2 Window positions (current and before checking). core.with_context_marks hooks them into tracking only during the operation. This avoids storing Window state permanently in Buffer or reimplementing the existing Raw/UTF-8 column conversion and deletion rules. Clamp the cursor to a boundary only when jumping to a mark. Preserve the stored coordinates as observed.

Undo saves named values only for lowercase and Visual marks. Keep tracking for uppercase, numbered, and special positions separate from lowercase restoration. Empty undo reservations are retained for history position calculations and leave text/version/modified intact. Preserve both the aggregate minimum position of [] and the . mark of the last processed entry without collapsing them into one value. The reference is the behavior of mark.c/undo.c/register.c and actual full-state observations.

Revisit on additional counterexamples among 10000 generated inputs, M3 Ex mark/undo, and M4 jumps to unloaded files and the jump list. Both recorded and live runs passed the 10,000 generated states, all existing corpora, 424 Rust/ignore0, and performance checks, completing the mark item. Full CI itself exited 1 because the reference Vim was unspecified. The 5 commands left unrun against the same source completed with exit 0 after specifying the auxiliary Vim. Full CI success on a fresh clone remains a separate final release criterion. Capture counterexamples as regressions and resolve them without classifying them as known differences.


## Undo Save Ranges from Generated Counterexamples

Add UndoSave::{Save, Continue} to Transaction so the save range for continued Insert input is independent of the number of Edits. Rejected alternatives included putting it in MarkPolicy, using a Buffer flag to switch the next apply, and unconditionally merging all overlapping saves. The engine distinguishes a new request from a continuation within the same Insert, and core applies line-count differences only within the immediately preceding range. Preserve the Edit sequence, inverse Edits, version, and change notifications, with Buffer.apply remaining the sole entry point for text mutations.

Remove the inference that every Linewise insertion into an empty buffer is a put. Only put reserves the original empty line. Explicitly handle o/O, the extra following line for blockwise put, and saving the first line of a multiline c separately. During history navigation, record the PC mark before each node and restore it if the move fails. Appending lines does not move marks that remain beyond EOF. Preserve the direction of saved Visual values and order them in the getter. For operation marks from a deletion of a line containing raw bytes, convert the pre-deletion native column to the new text's internal column.

Pin the canonical SHA of the 10,000 generated inputs to f15834fe6c5ea0996e7d2706cd9cede6d1e0efb35ef9945e2c18725b436a06b3. Capture new counterexamples as regressions and retain the existing corpus, targets, and comparison fields. Parallelize only observations in independent ptys and report failures in input order. Verify the reporting path with an older pinned ELF, including failure, atom minimization, and exit status 1. Revisit with new native counterexamples, save boundaries when introducing Ex/mappings, or measured performance below target.


## Ex Parsing Boundary

The first M3 item is a pure parser in rv-ex, with no runtime Buffer or cursor state in the syntax. RangeSpec/Address hold current line, last line, numbers, marks, searches, and offset/comma/semicolon unresolved. Execution uses parse_next. Validating the entire line up front would discard successful commands preceding a later error. Use parse_line for unit verification and syntax checks.

Store command names, shortest abbreviations, BarPolicy, and trailing comments in a table. All 255 prefixes for 53 definitions were checked against Vim8.2's fullcommand(). :la means last and :tabn means tabnext, so they are rejected as abbreviations for later/tabnew. Use checked arithmetic for numeric ranges, leaving runtime line limits to execution. The ! in :s! is a delimiter, while the ! in :r! indicates shell form, whose following bar does not split Ex commands. Retain trailing whitespace in normal and escaped trailing whitespace in filenames.

Per-command range/force restrictions, ExHandler injection, continuation after I/O, command execution, and mappings/regex/options are subsequent work. Keep their implementation status, M3 checklist items, differential corpus, and fuzzing criteria open for separate verification. Revisit if native Vim supplies a new counterexample or if asynchronous commands or normal/global execution cannot preserve order or undo within this boundary.


## ExHandler Reentrancy and Pending I/O Integration

The engine's ExHandler takes &self and &mut Editor and returns Result<Vec<Effect>, String>. Editor clones the Rc before the call, allowing synchronous reentry into the same handler. Temporarily removing it with Option::take would send nested Ex back to the M1 entry point. The main-thread Editor also has no need for Arc/Mutex. Syntax stays in rv-ex, with no reverse dependency from engine.

An Err from the injected handler stops generated input. An empty Ok is success and lets the macro continue even when an old message remains. An Editor without injection uses the existing M1 file_command, and the executable still does so. This verifies the injection API only. M3's executable injection and M1 entry-point replacement remain open.

The next integration must delegate structured file operations to existing pending_save/recover and associate the continuation in :w | q with the request and successfully saved version so it waits for the save. Running all commands immediately would wrongly reject q while the buffer is still unsaved. Before injecting into the executable, capture stale replies, failures, version mismatches, input and interruption during a save, and :wq Quit and subsequent behavior in tests written first. Revisit if the current Result boundary cannot retain the asynchronous continuation. Integration remains pending until verified.


## API for File Operations Separate from Syntax

Expose FileCommand::{Write, Quit, Recover} in engine, with execute_file_command returning Result<Vec<Effect>, String>. Reusing the old string-based file_command from rv-ex would parse twice and was rejected. Callers pass the exact parsed PathBuf, retaining trailing whitespace. The M1 string entry point still trims before delegating to this API, preserving existing callers and output.

Centralize pending_save/recover, force, original format/expected metadata, roundtrip warning, saved version, and dirty checks in the existing implementation. :e/:r, ranged :w, execution from the Ex parser, and continuations linked to a request have yet to enter this API. The M3 file MVP check remains open. Revisit if Ex continuations or ranged writes require a different result or snapshot scope.


## Ex Continuations That Wait for a Save

PendingEx stores the continuation string and original input source and links to the existing PendingSave by request ID. defer accepts only an existing save request and prevents overwrites by duplicate registration or another direct Ex call while the save is pending. The input loop stops consuming keys while PendingEx exists and avoids a busy loop by not reissuing ContinueInput. Use the request and saved version verified by finish_save to determine success, independently of message.

On success, execute the next Ex command first, register another save wait if needed, and then resume the original queue. Failure or version mismatch discards only generated input, preserving Typed input. Quit discards remaining Ex commands and keys. Ctrl-C drops the Ex wait and clears the quit flag for the same save. Already issued I/O continues, and its eventual completion goes through the existing snapshot and dirty checks.

This implements engine-side save/recovery continuations. rv-ex execution and main injection are still pending. Verify each operation's completion order and undo in tests written first before reusing the mechanism for load, shell, or normal/global waits. Revisit if a single PendingEx cannot retain a parent continuation during multistage Ex execution.


## Connecting the Executable's Ex Entry Point to Executor

rv-ex's Executor implements ExHandler, and main injects it as an Rc when creating Editor. The pure parse_next reads one command for dispatch to structured FileCommand. When it issues a save/recovery Effect, link the remaining input through defer_ex_after_save and parse the next command after completion. This preserves a save before a later syntax error and prevents q from running before the pending save.

The initial integration handles M1 write/quit/wq/recover and their abbreviations. Interpret filename escapes/Ctrl-V and %/#, preserving escaped trailing spaces and literal %. Partial ranges, append, shell writes, ++ arguments, filename modifiers, numbers, and environment/glob/home expansion are unimplemented and produce errors instead of writing to an approximated ordinary filename. These and :e/:r remain M3 file MVP work, outside known differences, and the overall file MVP check remains open.

An Editor without injection retains the M1 entry point for engine-only verification and embedding. The executable always injects Executor. Use a pty to compare full names, abbreviations, save continuations, filenames, and failures with native Vim. Revisit if dispatching one command at a time fails to preserve earlier successes, input order, or undo for future synchronous editing commands or load/shell completion.


## Reloading the Same Buffer and Undo

Native :e! retains the buffer's history. Checked 6+5 real pty observations and the pinned source in ex_cmds.c/do_ecmd, fileio.c/READ_KEEP_UNDO, and undo.c/u_find_first_changed. Reloading identical contents still creates a separate undo entry and preserves named/Visual/change marks. The current cursor returns to the first non-whitespace of the original line, while the undo cursor may go to the first changed line. Keep those positions distinct. Also observed :e rejecting dirty buffers, [] spanning all lines after reload, and retention of . and " beyond EOF.

Reload the same file with :e! without using existing open_file's approach of constructing a Buffer and losing history and marks. First add MarkPolicy::Reload { empty } to core for whole-text replacement Transactions. All text changes go through Buffer::apply. Marks preserve native coordinates, using existing core conversions for old raw columns and new Unicode/raw-byte columns. Specify empty explicitly as a logical load state. The caller handles UndoSave and close_undo_group separately.

This item covers only whole-text replacement in core. :e execution/force, asynchronous load continuations, cursor restoration, and [] updates are still pending and will be covered by the next integration tests. Revisit for new native reload/undo/mark counterexamples or if load failure or new-file initialization cannot use the same policy.


## :e Load Continuation and Undo Numbers After Unloading

`:e` uses the existing load worker through FileCommand::Edit. PendingLoad records a purpose distinguishing startup loads from Ex loads. defer_ex_after_load links the remainder of the Ex input and its source to the request. On success, update the buffer, metadata, and saved version before continuing. Failure discards Ex and generated input and preserves Typed input. Ctrl-C clears the load wait and ignores the late response from already issued I/O. Interrupting a save still cancels only Quit and accepts completion.

:e! on the same file creates an independent history entry through Reload/Save. Returning to an existing buffer from another file drops undo entries because Vim unloads buffers with hidden off by default, but preserves change numbers. Further native undotree observations confirmed that seq_cur differs from seq_last after undo, the next edit gets seq_last+1, and undoing it goes to 0. A single offset cannot represent this. Store the current number at the history root separately from the last assigned number. Reset also uses Buffer::apply for text and updates version, notifications, and mark coordinates.

Compare text/cursor/41register/71mark and saved bytes with ex-driver using real files and native keystrokes. Preserve the existing startup load behavior. :r, partial-range writes, and additional filename specifications are outside this item, so the file MVP and M3 exit criteria remain open. Revisit if a new :e/undo counterexample appears or M4 hidden/multiple Window support requires explicit load states.

The 9 native observations for the upcoming :r are stored in /tmp/rust-vim-m3-read-native.json. A range inserts at its end address (0 means the beginning), and the cursor moves to the first non-whitespace of the first inserted line. Reading an empty or nonexistent file still reserves an undo entry, while modified stays clear if the text stays unchanged. The :e rule that a nonexistent file becomes a new buffer does not carry over to :r. Use tests written first to distinguish load results, reservations, marks, and failure. These native-only observations count as research and provide no Rust :r implementation or differential passes.

## Ex Range Resolution Boundary

ResolvedRange holds 1-based Ex line numbers. Each command determines whether 0 is allowed and what default range to use. The resolver handles numeric/current/last/offset addresses and delegates marks and searches to callbacks that receive the current line. Return the current line as updated by semicolon. Resolution itself leaves Editor untouched. Keep actual search engine behavior for integration. Reversed ranges are errors at this stage. Check interactive swapping confirmation and related behavior against native Vim when connecting execution. Revisit if a new counterexample changes runtime address evaluation order or cursor state on errors.


## :r Loading and Undo Reservation

FileCommand::Read takes a resolved insertion line number and records it in PendingLoad. Completion differs from :e, which replaces name and format. Insert into the original buffer with Buffer::apply. At the start, save_undo_lines reserves an empty save range. On success, UndoSave::Continue and Linewise add the line count. This retains Vim's history reservation when an empty or failed read leaves the text intact. Register the source as the alternate name at the start.

The 87 native observations verified ordinary, start, end, empty, and Unicode cases, undo/redo, comma/semicolon, chained Ex, and macros. Actual undo positions disproved the hypothesis that a semicolon range result should always be applied to the current cursor. Search addresses, shell reads, and additional filename arguments remain open for later M3 integration. Revisit for new native counterexamples involving read failure, ranges, or undo.

## Snapshot for Partial-Range Writes

Snapshot::select_lines takes a 0-based half-open line range and returns an immutable save snapshot. Remove the final separator LF of the selection and delegate the file's final LF to existing FileOptions. Rebase raw-byte positions to the start of the range and keep the original snapshot's version for matching notifications. Neither editing the source Buffer nor rebuilding through a temporary Buffer is needed. For the entire text, clone the snapshot to preserve existing sharing and empty-file state. A partial range with an empty string still represents an empty line. The later write path must track full and partial writes separately so a successful partial write does not mark the original Buffer clean. Revisit if native evidence contradicts line-ending, encoding, or raw-byte save behavior.


## Version and Exit Handling for Partial-Range Writes

FileCommand::WriteRange sends the contents selected by Snapshot::select_lines to the existing save worker. PendingSave.whole distinguishes updating the original Buffer's saved version from successful save I/O. After overwriting with a partial range, update only metadata and preserve dirty and original FileOptions. Change only the save output's endofline based on the end of the range. After saving, `:wq` refuses to quit if dirty remains and force is absent. A subsequent `q` uses the dirty check. Update operation marks to the start columns of the saved lines. Revisit if further native differential comparisons supply a counterexample. Append/shell/++ arguments/search addresses and other M3 items remain open after this integration.


## Lexical Processing of Filename Modifiers

Move :h/:t/:r/:e processing into rv-ex's filename module and return the length of modifiers consumed and the transformed string. Follow reference Vim's filepath.c modify_fname and observed behavior: repeated h, one t, then repeated r/e, without generalizing the sequence into an arbitrary loop. Preserve the start and end positions in the original string for :e:e. The h in :t:h remains an unconsumed literal. If a modifier produces an empty result, reject it before joining subsequent literals. :p/:./:~/substitution and other modifiers remain open. Revisit if native Ex supplies counterexamples involving save destinations or unconsumed suffixes.


## Absolute Filename Resolution at the I/O Boundary

:p is more than Components normalization. Reference Vim observations showed that it resolves an existing relative parent to a physical path, but preserves missing/../file if the parent does not exist. Absolute paths normally preserve links, but dot components trigger parent resolution. Directories get a trailing slash. Implement this in the executable's fileio::absolute_filename, taking a home-expanded Path and the absolute cwd at request time. Preserve raw OsStr bytes and use canonicalize and explicit cwd to avoid Vim's temporary chdir. Keep filesystem access out of Editor::handle and call this through a later Effect/Event integration. Ex support for :p remains pending at this stage. Revisit if actual Vim path results or the I/O boundary supply a counterexample.


## Ex Continuation for Filename Resolution

Add a filename resolution kind to the existing PendingEx and use the same input wait and interruption path as save/load. resolve_ex_filename stores a unique request ID, the PathBuf to resolve, original continuation string, and input source. Match the response by ID and kind, consume it once, and pass the typed path through ExHandler::resume_filename. A bar or quote inside the resolved path remains path data without reinserting it into the Ex command. The default resume implementation returns an explicit error, preserving compatibility with existing handlers. Capture cwd at I/O submission and send the actual work to the worker. User-facing :p remains open until connected to Ex syntax. Revisit if chained expansion, save, or load mixes up requests or input sources.


## Multiple :p Expansions and Filename Identity

Executor stores an array of resolved PathBuf values in PendingEx and consumes them in order while parsing filenames from the same original command. An unresolved :p issues the next request, and file operations begin once all expansions are resolved. The resolved paths stay typed without escaping and reinserting them into the command. If the source is a registered buffer name, link the absolute name to its BufferId as well, retaining the original display name. Use this identity for save association, expected metadata, protection against partial overwrites, and reload target resolution.

Native comparisons showed that :r of the current file sets # to the current name and that existing 0-byte files retain endofline=true. read sets alternate even for the same BufferId. Set endofline for empty files during normal and recovery loads, preserving the codec decode/encode round-trip contract itself. Saves of empty snapshots already suppress the newline through is_empty_buffer, and later input uses the original endofline value. Revisit for native counterexamples involving links, aliases, empty files, or multiple expansions.


## I/O Processing for Relative Filename Modifiers

path_modifiers accepts home for home expansion and the absolute cwd at request time. It processes one leading :p followed by repeated :./:~/Linux :8 modifiers and returns the consumed length. The full_filename helper shared with absolute_filename keeps :p's forced normalization of dot components and trailing directory slash separate from relativization. :. removes the prefix only when there is a slash at the cwd boundary, retaining the original spelling for cwd itself and paths outside it. :~ abbreviates at the home directory boundary and passes a home-relative flag to the following :.. If home is unknown, skip abbreviation. Keep raw OsStr bytes and preserve the process cwd.

This is an I/O component, with Ex request/response integration for :./:~ to follow. Keep the resolved value and absolute name used for buffer identity separate. Relative strings are unsuitable for the existing absolute-name association. Revisit if native evidence contradicts link handling, cwd/home boundaries, modifier order, or raw-byte handling.


## Filename Response Value and Identity

Change FilenameResolved's successful payload to ResolvedFilename { value, absolute }. Pass only value to Ex handler resumption and resolution history. Use only absolute for the BufferId's absolute-name association. This prevents relative or home-relative names from overwriting absolute name records. The existing :p yields identical fields and is constructed by conversion from PathBuf. Preserve request ID, failure, cancellation, and continuation rules. The next integration will use this type when issuing :./:~ requests.


## Filename Requests with Modifiers

Store path and modifiers in ModifyFilename and connect it to the existing PendingEx request ID, history, and cancellation path. main captures cwd and home when accepting the request and passes them to the worker's resolve_filename_modifiers. The response separates the value after applying modifiers from the absolute name of the original path. Return an error for modifiers the I/O side did not consume, including lexical modifiers. The next integration will split I/O modifiers from subsequent lexical modifiers in Ex when issuing a request.


## Ex Resumption for Relative Modifiers and Startup Names

rv-ex sends a leading :p and subsequent :./:~/8 together in one I/O request, then applies the remaining lexical modifiers to the returned value. If the final value still contains ~/, issue a :p request to expand home before starting the file operation. Escaped leading tildes stay literal. Register relative values whose identity was verified by I/O as BufferId aliases, preserving overwrite protection and metadata checks for the current file.

Full-state comparison with native Vim started inside cwd confirmed that Vim also abbreviates the startup filename relative to cwd. main/ex-driver use the I/O boundary's startup_filename to match the initial display name. Paths outside cwd retain their original spelling. Revisit with additional native counterexamples involving cwd changes, links, home-relative names, or name tracking.


## Numbered Filename Expansion

Consume the ASCII digits immediately after # as a checked u32. 0 uses the alternate name, and positive numbers look up names in Editor's existing buffer_numbers. Allow leading zeros. Unregistered numbers, unnamed buffers, or digit overflow prevent the save request and subsequent Ex commands from running. Pass the text after the digits to existing modifier processing. The number-to-name lookup is a read-only engine API without I/O. Revisit if native observations contradict number interpretation or name assignment order.


## Environment Variable Expansion Preprocessing

expand_environment takes a Path and variable lookup callback and expands defined, nonempty $NAME/${NAME} values once. Preserve the raw bytes of the value and original path. If the value ends and the following text begins with a slash, consume one slash from the latter. Preserve escapes, undefined variables, empty values, and incomplete braces for later processing. Follow the rules confirmed in Vim's misc1.c expand_env_esc and actual Ex save destinations.

Vim's later wildcard/shell expansion handles unresolved variables, and $MISSING and ${MISSING} produce different final results. Preprocessing alone leaves Ex environment expansion incomplete. Look up only the requested names through a callback, without collecting the whole environment. This native verification passed only the synthetic RV_PATH_TEST to the child process and kept existing HOME and other variables intact. Revisit if actual Ex supplies a counterexample for expansion order, escapes, or raw bytes.


## Expansion Paths After Environment Preprocessing

prepare_environment returns the preprocessed pattern as EnvironmentExpansion::Internal or Shell. Following reference Vim filepath.c has_env_var and its later dispatch, use the unresolved-environment Shell path only if an unescaped $ or leading ~ remains. This includes $ appearing in a variable value, with no recursive lookup. Internal means no environment variables remain, while glob and other special-character processing may still be pending. Both paths preserve raw bytes and escapes and cannot be used directly as successful file-operation values. Later shell processing and Ex integration remain open.


## Matching Glob Path Components

glob_component_matches handles *, ?, character classes, and escapes in a single component. Convert ByteText raw bytes to symbols distinct from Unicode. ? consumes one UTF-8 character or raw byte. Match Vim by treating [!a] as a set and [^a] as negation, and allow a leading dot only for a pattern starting with a literal dot. An escaped hyphen inside a class does not form a range. Matching uses dynamic programming without recursive backtracking.

Reject recursive glob and braces in this function to avoid approximate handling. Filesystem traversal, additional syntax such as named character classes, recursive glob/braces, the shell path, and Ex integration remain subsequent work. Component matches verify only that part of globbing. Revisit if native evidence contradicts ordinary globs, Unicode, raw bytes, or hidden names.


## Enumerating Real Paths for Ordinary Globs

glob_paths matches each component from an explicit cwd and traverses files, directories, and links to enumerate candidates. No matches yield an empty array, leaving no-match policy to callers. A trailing slash requires a directory, and broken links are excluded as in ordinary Vim globs. Missing, non-directory, or inaccessible parents yield no candidates. Return other I/O failures. Sort results by raw bytes and preserve display spellings such as ./, .., and repeated slashes. Recursive glob/braces, additional syntax, the shell path, and Ex single-candidate selection remain subsequent work. Revisit if native enumeration, errors, or display order supply a counterexample.


## Named Character Classes in Globs

Recognize [:alnum:]/alpha/blank/cntrl/digit/graph/lower/print/punct/space/upper/xdigit inside glob sets. Support unions with ordinary characters and ranges and negation via leading ^. Following native behavior and the reference source, alpha and similar classes are ASCII, lower/upper are Unicode (lower excludes ª/º), and print excludes Vim's non-display ranges. A hyphen range cannot cross a named item. Unknown classes produce an explicit error. Keep the literal-dot rule for hidden names. Revisit if native behavior contradicts the Unicode version, additional classes, or raw-byte handling.


## Early Dispatch for Special Unix Globs

Native {a,a} retains duplicates, and {a} does not expand to a. Reference Vim's Unix SPECIAL_WILDCHAR covers backticks, single quotes, and {, and delegates to a platform-specific shell path before environment preprocessing. Expanding braces independently in ordinary globbing and then sorting/deduplicating everything was rejected. prepare_filename_pattern checks escapes, newline termination, and the presence of closing delimiters according to the reference source. Pass special patterns as raw bytes before environment substitution. `=expr` is a Vim expression, so report it as unsupported without sending it to the shell.

The current shell observed in reference Vim is /usr/bin/zsh. The later execution service must take an explicit shell and honor that setting. This branch alone leaves brace and shell expansion pending.


## Actual Filename Expansion with the Configured Shell

shell_expand_paths takes an explicit shell/cwd and a flag equivalent to KEEPDOLLAR. Ordinary internal patterns go to glob_paths, and only special patterns go to the shell. Build commands according to Vim's SHELL_SPECIAL and rules inside and outside backticks, using -G and print -N with zsh and a vimglob function with POSIX sh shells. Run an entirely backtick-quoted command directly and read newline-delimited output. Exclude nonexistent candidates and append a slash to directories. Preserve order and duplicates without global sorting or deduplication.

Return explicit errors for unsupported output formats such as csh and for failed processes. Do not execute expression expansions. This mode checks existence like ordinary globbing. The NOTFOUND policy that allows new Ex save destinations, cancellation/timeouts, settings, and Ex integration remain subsequent work. Revisit if native evidence contradicts shell settings, separators, or special characters.


## New Save Destinations and Selecting One Candidate

Give expand_filename_candidates an explicit allow_missing flag. The existing-files-only shell_expand_paths delegates with false. If internal globbing finds no match, unescape the original pattern once and return it as a new-file candidate. In shell results, preserve nonexistent and empty candidates when counting, and keep the original pattern if there is no output. Strip only the terminating NUL/newline and retain empty arguments. single_filename accepts exactly one nonempty candidate and rejects multiple candidates even if identical. Neither policy independently sorts or deduplicates glob results.

Reference Vim's write! confirmed that missing* retains the new name and {new,new}/{,new} produce multiple-candidate errors. Unsupported-shell errors, timeout/cancellation, shell configuration, request/response handling, and Ex integration remain subsequent work. The file MVP remains open after candidate selection.


## I/O Pipeline for Filename Expansion

resolve_filename_pattern connects initial Ex environment preprocessing, internal glob or shell expansion, new-path retention, and single-candidate selection, returning the selected value and absolute name. Ex runs expand_env_esc before gen_expand_wildcards too, so do not pass a defined ${NAME} to the shell as a brace expression first. Enable KEEPDOLLAR when passing unresolved variables to the shell. Pass only the requested name to the variable lookup callback.

Special syntax introduced by a variable value requires further native compatibility verification and currently returns an explicit unsupported error. It cannot succeed as a literal save name. When retaining new candidates, also strip just one terminating separator from shell output and distinguish it from an actual empty argument. Cancellation/timeout, shell settings, Ex request integration, and the special syntax above remain open.


## Environment and Glob Expansion Requests from Ex

ExpandFilename holds the pattern and request ID and uses existing PendingEx history, resumption, and cancellation paths. rv-ex tracks the positions of quoted characters and restores escapes in the complete wildcard pattern. Special characters in names inserted by %/# stay literal as well. Pass the response path directly to FileCommand without reinserting it into Ex.

main/ex-driver obtain cwd and SHELL, defaulting to /bin/sh if unset, and call the I/O pipeline. Environment lookup gets only the requested variable. :set support for the shell option, process cancellation/timeout, special syntax introduced by variable values, and recursive glob remain open.


## Expansion Process Deadline and Cancellation

run_expansion_process starts the child in its own process group and reads stdout/stderr concurrently in separate readers. Completion requires both pipes to close even if the parent already exited. On timeout or AtomicBool cancellation, send KILL to the owned group and wait to reap the parent. The I/O layer uses this runner for shell expansion, with a default deadline of 10 seconds at this stage. UI cancellation token integration remains future work.

For group termination, add the already locked rustix 1.1.6 as a direct dependency with the process feature. Use the safe kill_process_group API without fetching a new crate version or writing custom unsafe code. Follow the Linux-only default. Revisit if child/pipe survival, cancellation races, configured deadlines, or performance supply counterexamples.


## Passing Control Through the Expansion Pipeline

ExpansionControl holds the shell execution timeout and a reference to a cancellation AtomicBool. Pass the same control from resolve_filename_pattern_controlled through expand_filename_candidates_controlled to run_expansion_process. Existing APIs delegate with the default control of 10 seconds and no cancellation. Check cancellation before startup and at pipeline boundaries, skipping variable lookups and process launches for requests already cancelled. Fine-grained cancellation during ordinary glob traversal and a registry to find tokens by UI request ID remain separate integration tasks. Physical Ctrl-C cancellation of a real process still needs that wiring.


## Expansion Worker Request IDs and Generations

The main loop owns ExpansionRegistry exclusively, and workers hold only ExpansionLease. Reject duplicate registered IDs. Cancellation removes the registration and signals the token. When an old lease completes, check its generation by Arc identity before removal, protecting the new request if an ID is reused after cancellation. Dropping the registry cancels all remaining tokens. Dropping a lease does not cancel other requests. Keep the Mutex limited to registration operations and AtomicBool writes, with no process waits or I/O. UI notification integration comes next, with physical Ctrl-C still pending. Revisit for race or request ID counterexamples.


## Connecting Physical Ctrl-C to Expansion Requests

engine returns CancelFilename exactly once when cancelling a pending filename request. The executable's submit passes the ID to the registry. The ExpandFilename worker obtains the 10-second timeout and cancellation token from the registered lease and passes them to the controlled API. Cancel ResolveFilename/ModifyFilename with the same notification type. If no registration exists, do nothing. Save and load interruptions retain their existing handling and issue no such Effect. Dropping the registry in the main loop also cancels unfinished shell work.

The pty regression sends physical Ctrl-C after the shell's started marker. It independently checks that a subsequent save and exit complete within 2 seconds, terminal settings are restored, and no finished marker appears after 3 seconds. Fine-grained cancellation during ordinary glob traversal and options for the shell/deadline remain future work. Revisit for cancellation/completion races, surviving descendants, or dropped subsequent Typed input.


## Cooperative Cancellation and Remaining Time for Ordinary Globs

ExpansionDeadline starts at the controlled API boundary and checks the cancellation token and elapsed time. Pass only the remaining time to internal globbing and shell execution. Time spent calling environment lookup and parsing output lines counts against the deadline. Check again after resolving the final absolute name. Ordinary globbing checks control at each path component, parent, directory entry, and name-matching token, every 1024 characters, and before and after sorting candidates. On interruption, return Err for the entire operation. Partial candidates and fallback to nonexistent names are discarded.

An OS read_dir/metadata call or user-supplied lookup itself runs to return, then control is checked. Shell processes still use process group termination. Unit tests inject checkpoints to deterministically fail mid-enumeration or mid-match. The public pipeline is verified with a zero deadline and a slow lookup. Revisit if large sorts, slow filesystems, or huge patterns expose problematic cancellation delays.


## Special Expansion Introduced by Environment Values

Vim 8.2.3995's ex_docmd.c:expand_filename rechecks wildcards after environment preprocessing, and misc1.c:expand_env_esc escapes spaces and tabs in substituted environment values when esc is set. Local native write observations confirmed that an environment value of {new}, a quoted name, or a `true` with no output can become a save destination, while braces producing multiple candidates are rejected. Removed the blanket unsupported error because it differed from this behavior.

The public expand_environment retains its existing preprocessed result. Only Ex's resolve_filename_pattern escapes spaces and tabs in substituted values. Later glob or shell processing consumes the escapes, preserving backslashes in environment values alongside spaces. The existing environment value containing `touch injected` still has its space escaped first, as in Vim, so the command name cannot resolve and produces no side effect. This matches Vim's expansion order and does not prohibit environment-derived command execution in general. Complex nested variables/backticks, shell settings, and unsupported syntax still need verification. Revisit for native differential counterexamples.


## Recursive Glob Paths, Duplicates, and Depth

Following Vim 8.2.3995's filepath.c:unix_expandpath and local native observations, recursive globbing starts both on a standalone `**` and on consecutive stars inside a component. After matching the initial component, match descendants as `**` without requiring the original prefix or suffix. A standalone `**/` tries 0 levels, but does not drop only the final directory separator to add the parent itself. Process explicit transitions on a stack without growing Rust's call stack. Check existing cancellation and deadline controls at each state and during enumeration and matching.

Native Vim returns the same path multiple times for patterns such as `**/**/leaf`, so remove result deduplication and retain each path's candidate. Follow symlink aliases without tracking visited inodes. Limit recursive calls to 100, matching native Vim. Each call also matches its immediate children, so `**/leaf` includes leaf through depth 101. If the OS refuses opendir because of a link cycle or overlong name, treat that branch as yielding no candidates. Propagate cancellation/timeout Err to the whole request. Revisit for native counterexamples involving depth, separators, duplicates, links, or compound components.


## Shell Option Definition Table and Value at Request Time

Add the design's OptionDef/OptionValue/OptionScope to engine, starting with the global string shell/sh. Use OsString for Str to preserve Linux shell paths. The executable and differential driver inject startup SHELL as the value and default, keeping environment reads out of engine. Fall back to /bin/sh when undefined and preserve an explicitly empty value. Reject updates of the wrong type and unknown names. Store the runtime default separately from the table's ordinary default so sh& can restore it.

Ex set execution resolves full names and abbreviations from the definition table and supports string assignment, append/prepend, removing the first matching substring, querying, and resetting. Apply multiple arguments in order and preserve earlier successes when a later argument is invalid. After synchronous set, return to the Executor loop so long command chains do not grow Rust's stack. ExpandFilename copies the current shell PathBuf and the worker does not reread the environment or Editor afterward. Bool/Int operations, other definitions, local scope, expansion of environment values in set assignments, shellcmdflag, and related work are still pending. Keep the overall set check open. Revisit for native counterexamples involving string syntax, queries, defaults, or chained execution.


## Fallback on Shell Failure and Silent Ex Continuation

Real Ex comparisons with the shell set to /bin/false confirmed that native Vim saves to the original quoted name when ordinary expansion fails. On a nonzero exit, os_unix.c:mch_expand_wildcards returns FAIL for STYLE_BT and takes the notfound path otherwise. Ordinary expansion allowing new names falls back to literal_pattern on launch failure or nonzero exit. Programs without sh in their basename also use the ordinary echo form. csh output format remains unimplemented.

A real pty also showed that a failed backtick file operation performed no save, emitted no error, and continued to q!. An ordinary Err would stop continuation, so the Ex-specific I/O API uses Result<Option<ResolvedFilename>, IoError> and maps Ok(None) to FilenameExpansionSkipped. engine verifies and consumes the pending ID once, and ExHandler::skip_filename purely parses the original command and executes the remainder. Ignore cancelled or stale notifications. A skipped operation neither registers a successful path alias nor saves. The existing standalone I/O API continues to return Err for the same failure.

Distinguish Spawn from Other internal process errors without inferring failure types from message strings. Cancellation, timeout, and pipe read errors are Other, so they produce neither fallback to the original name nor silent skipping. Revisit for native counterexamples involving shell failure, subsequent Ex, or generated input.


## shellcmdflag Argument Boundaries and Value at Request Time

Following Vim 8.2.3995's os_unix.c:unix_build_argv, register shellcmdflag/shcf with a default of -c in the definition table and have ExpandFilename copy the OsString. I/O's ExpansionShell borrows program and command_flag and carries them from the configured Ex resolution API through shell launch. Existing APIs taking only a Path supply -c and preserve their contract.

Split the flag on spaces and tabs without shell quote parsing, so quotes are included in argv. An empty flag adds no argument. Leading whitespace adds an initial empty argument. This boundary was confirmed in the native source and actual Ex argv captures. Native Vim appends a redirect to a temporary output file to the final script argument, while Rust collects output through a pipe. Differential comparisons therefore check the flag's argv and total argument count, and compare script semantics through full state and saved contents.

Real Ex supplied a counterexample in which a quoted tab in a Typed set value disappeared. Preserve a tab immediately after a backslash in command-line input. Completion on unquoted tabs and arbitrary Ctrl-V control-character input remain separate open items. shellquote/shellxquote, additional argv parsing for the shell value itself, and environment expansion in set values are also pending. Revisit for counterexamples involving argument boundaries, raw bytes, races between settings changes and request issuance, or native exit status.


## Crate Ownership of OptionDef

The checklist put the OptionDef table in rv-ex, but Editor needs type checks, defaults, and current values for Effects. rv-engine owns the OptionDef data model and table so both crates can use the same definition without depending on rv-ex from engine. rv-ex resolves set syntax using the public table. The ownership change preserves the dependency direction between parsing/execution and state without reducing scope or required syntax. Corrected the checklist's ownership entry and kept the unverified overall check open. Revisit if dynamically registered options require injection when extensions are added.


## Shell Quoting Settings and Filename Expansion

Native Vim 8.2.3995's misc2.c:call_shell applies shellxquote to the entire script. References to shellquote in ex_cmds.c and similar files concern external commands, and filename expansion does not use it. Add shq/sxq/sxe as empty global strings to the definition table. ExpandFilename copies only sxq/sxe at request time. shq values and queries work, while execution of external commands such as !: remains pending.

For sxq starting with (, use ) as the closer. For sxq starting with "(, use )". For other values, use the same string at both ends. sxe caret escaping applies only if sxq starts with (. As in strings.c:vim_strsave_escaped_ext, preserve valid multibyte UTF-8 characters intact and apply escaping to single or invalid bytes. Use OsString and ByteText to preserve raw bytes.

Native quoting encloses the output redirect as well. Using only pipe output for a quoted command changes behavior when sxe includes characters such as >. Only when sxq is nonempty, create an owned temporary directory with tempfile::Builder and an unused output name 0. Insert the redirect in the same position as native Vim before wrapping. Monitor the child with the existing group/cancellation/deadline runner, read output on success, and clean up through RAII on every return path. Without quoting, preserve the existing pipe output. If a successful command creates no output file, expansion allowing new names falls back to the original name, like native notfound. Revisit for native quoting/redirect counterexamples, leftover temporary resources, or cancellation/deadline or raw-byte counterexamples.


## Unix argv Parsing for the shell Value

Follow Vim 8.2.3995's misc2.c:mch_parse_cmd and Unix charset.c:rem_backslash. Split the shell value on spaces/tabs, remove double quotes, and copy the byte after a backslash literally. Single quotes receive no special treatment, and an unclosed double quote is accepted. Preserve empty quoted arguments, trailing backslashes, newlines within arguments, and non-UTF-8 bytes. The I/O boundary still takes a Path, now explicitly documented as a Unix shell setting string.

Determine the executable after attaching shellcmdflag and the script to the parsed shell argv. Native call_shell rejects an empty shell before parsing argv, so check that first. A nonempty whitespace-only shell parses to 0 arguments, allowing /bin/sh -c in shellcmdflag. Pass each argument separately to std::process::Command without another shell evaluation layer. Preserve shell style detection, request-time values, quoting, cancellation, and deadlines. Revisit for native quoting, escape, argv0, or raw-byte counterexamples.

## Quoted Tabs in set and Option Attributes

A new native case with a leading tab matched argv and saved contents but differed in the : register. Native shell has the P_EXPAND attribute, so Tab in a filename completion target does not remain as an input character. shellcmdflag lacks the attribute and preserves a quoted Tab in its value. Add expands_environment to OptionDef and use ExHandler's pure input classification so rv-ex can check the last set option against the same definition table. Share set tokenization and keep engine independent of rv-ex. Rerun the same native case with all comparison fields.

Actual environment expansion and filename completion remain open. The attribute alone does not implement either. At this stage, Tab is not inserted literally in filename completion targets. Revisit when implementing completion and control-character input such as Ctrl-V.


## Leading Whitespace in P_EXPAND Assignments and Empty-Shell Validation

A new real Ex case disproved the inference from mch_parse_cmd alone that flags can launch a command even with an empty shell. The caller misc2.c:call_shell first calls emsg and returns -1 when p_sh is empty. An empty shell in backtick expansion returns an ordinary Err and stops subsequent Ex commands. It does not become a silent backtick failure. Ordinary expansion instead warns and saves to the original name, a separate case still pending because the current path can return only Err.

option.c:option_expand and misc1.c:expand_env_esc also apply skipwhite to ordinary P_EXPAND assignments. In native option-only comparisons, sh=\ (space) assigned an empty string, while sh^=\ preserved the prepended space. Add pure preprocessing to ordinary rv-ex assignments only. Append, prepend, and removal skip it. A nonempty whitespace-only shell can use flags as the executable only when prepending or a similar operation preserves the value. Actual environment expansion and complete preprocessing, including MAXPATHL, remain open. Revisit for native counterexamples involving types, assignment operations, or preprocessing order.


## Distinguishing Macro and Typed Tabs

Filename-completion Tab classification applies only to Typed input. Native normal! @a replay of set with a quoted Tab preserved the shell value /bin/sh<TAB>-e. For Macro/Mapped input, send Tab to the command line as a character and let set tokenization handle quoting. Suppression of inserted characters for Typed P_EXPAND targets does not apply to Macro. Reproduced the regression in a new unit test, fixed the same input, and preserved existing Typed expectations. Revisit when extending input-source handling, Ctrl-V, and completion.


## Warning Continuation Still Needed for Ordinary Expansion with an Empty Shell

An additional native probe (/tmp/rust-vim-empty-shell-boundary-probe.json) showed that with an empty shell, write of an ordinary quoted name reports E91 while saving to the original name, and a backtick write does not save. The current empty-shell guard matches backticks but cannot represent ordinary expansion succeeding with a warning. Keep this out of intentional differences and prioritize preserving the warning in I/O results and Ex continuations. The M3 file MVP and release criteria remain open.


## Completing Ordinary Expansion with an Empty Shell as a Warned Operation

Implement the pending native behavior. Ex I/O gains FilenameExpansion with Resolved/Skipped/Warned. Ordinary expansion with an empty shell returns the original name together with IoError. Legacy APIs returning only Option/Result map warnings to Err to avoid silently losing diagnostics. The executable and ex-driver use the new diagnostic API. Continuation policy comes from typed results rather than shell strings or error messages.

Additional native probes (/tmp/rust-vim-warning-boundary-probe.py/json, warning-macro-probe.json) showed that write/read complete the current operation but stop subsequent Ex commands, edit continues Ex after loading, and wq! saves (later pty investigation additionally checked the interactive confirmation wait). The trailing x in a macro did not run even after edit/read. ExHandler therefore executes the current operation and returns a Continue/Stop policy. engine handles subsequent Ex and generated input independently. Preserve the warning in pending I/O and on successful completion, and give later errors such as save failures priority. Keep wq's exit as part of the current operation and implement the interactive confirmation wait. The warning is still consumed only once by request ID.

## Colon History When a Warning Discards Trailing Commands

Native full-state comparison showed a mismatch confined to the : register despite matching saved bytes. When do_one_cmd's next_cmdline is NULL, ex_docmd.c:do_cmdline moves new_last_cmdline to last_cmdline. Discarding trailing Ex on a warning prevents reaching the final command, so retain the previous history. PendingEx holds last_command from before the request and passes it through subsequent filename/save/load requests. Restore it when Stop discards the remainder. If there is no remainder, retain current history. This restores the correct prior value even after earlier I/O on the same line. Revisit for native counterexamples involving separators, history playback, warnings, or I/O ordering.


## Confirmation Input and Exit Wait After Warnings

Batch -es execution alone could not verify wait_return. Native pty comparison showed wq! waiting for Enter after the save instead of exiting. main.c:getout and message.c:wait_return confirmed that write/wq which retain a warning wait for confirmation after saving. edit clears did_emsg, so a later quit does not wait solely because of that previous warning. Discard stale generated input first.

Additional native multiline probes (/tmp/rust-vim-warning-enter-probe.py/json) confirmed that Enter for write/read/edit and edit→write does not move the cursor. The initial probe wrongly assumed vim_state switches cwd, so it was rerun with explicit chdir and the initial result discarded. engine has Continue/Quit confirmation states and consumes Enter/newline/space/Ctrl-C. Treat b/k/u/g as waiting keys for history scrolling. In Continue state, execute any other key once as normal input. Preserve Typed queue order and recording. The view renders the prompt from state, separately from the diagnostic string. Carry warnings through subsequent I/O and filename resolution without overwriting newer warnings or failures. Revisit for native confirmation-input, history, generated-input, or subsequent-exit counterexamples.


## Delegating set Environment and Home Expansion to the Worker

Pinned native option.c:option_expand, misc1.c:expand_env_esc/init_homedir, and 19 probes (/tmp/rust-vim-probe-option-env.py, option-env-probe.json) confirmed one-pass expansion for ordinary assignments only, preservation of undefined/empty values, whitespace, slashes, and the 4096-byte boundary. Reuse filename expansion's request ID, continuation, and cancellation mechanisms and add ExpandOption/OptionExpanded. Copying the whole startup environment into engine would require separate mechanisms for later environment assignments and user lookup. A synchronous OS callback in rv-ex would introduce synchronous waiting and another library I/O boundary. Use existing PendingEx and the registry with the same option types, scopes, and file formats.

set tokenization records the end of each word in the original input so resumption does not interpret quoting twice. Retain query messages produced before expansion in the same set command and combine them in order with later queries. Reread the current value before applying subsequent operations and issue the next filename request with the expanded shell/shcf. On failure, preserve that assignment's old value and the effects of earlier successful words.

For Linux home lookup, call getent passwd -- name through the existing bounded process runner and use the NSS result. Option values are not executed as shell expressions. Resolve symlinks in the current HOME with canonicalize, while preserving the original value when substituting $HOME. Home lookup gets the request's remaining time, and cancellation also stops descendants. getent is a runtime requirement. Unavailability returns a typed I/O error. A nonzero exit for an unknown user preserves the original spelling. Unregistered option types, Buffer/Window scopes, filename completion, and expression evaluation remain open M3 work. Revisit for native counterexamples involving boundaries, quoting, user resolution, or continuation order.


## Shared set Processing for Global Bool/Int Options

Use M3's declarative table and add ignorecase/smartcase/timeout/ttimeout and timeoutlen/ttimeoutlen. Dispatch Bool/Int/Str processing by type without adding per-option syntax branches. Name resolution tries full names/abbreviations first, then no/inv prefixes. A ? query displays the current value even with a prefix, while ordinary numeric/string assignments reject prefixes. &/&vi/&vim restore the same default for the current definitions. Extend the default representation when adding an option whose vi and Vim defaults differ.

Checked native option.c Bool/numeric branches, set_num_option, and 51 probes (/tmp/rust-vim-probe-typed-options.py, typed-options-probe.json). For Int, ^= multiplies. 08 is base-10 8 and 010 is base-8 8. Explicitly implement input saturation and 64bit arithmetic wrapping to avoid Rust debug/release differences. A negative timeoutlen is corrected to 0 with an E487-equivalent error, so add minimum to the definition table and apply the same policy through set_option. Successful earlier words and corrected values are retained even when a set command reports an error.

This change covers global value assignment/query and typed validation. Local definitions such as nu/sw, Buffer/Window values, use by search/mappings, and configuration file loading remain M3/M4 work. Overall set, search, and timer work remain open. Revisit for native numeric boundary, prefix, partial failure, or default counterexamples.


## Connecting Ex delete/yank to the Existing Line Operator

Checked native ex_docmd.c:ex_operators and register/count parsing. Resolve arguments and addresses in rv-ex and pass them to engine's execute_line_operator. Use the existing operate_line_range to preserve text, raw bytes, registers, mark tracking, and undo, customizing only delete's initial undo cursor and operation marks for Ex. yank keeps the cursor, and black-hole operations use the same existing mark semantics. Treat leading line 0 as 1 and count from the last address. A numeric argument is interpreted as a count rather than a numbered register.

Keep the existing resolve_range API and add resolve_range_with_current, which takes the current line as an in/out value. This makes semicolon progress available even on errors without exposing Editor to the parser. The Ex caller commits the current line and character position before returning the later error. Native comparisons on multicharacter lines also confirmed that Normal mode cursor clamping must prevent placement one character past EOL.

A probe for large counts (/tmp/rust-vim-ex-line-count-boundary.json) showed that native Vim clamps LONG_MAX from line 1 to EOF. When addition overflows from line 2/3, it can exit 1 before subsequent observation. yank produced E342 for an enormous allocation request. States that were never captured do not count as matches. Rust uses checked addition and errors without performing a successful deletion or enormous allocation. The corpus separately checks the largest non-overflowing count.

Preserve clipboard writes recorded during Ex even when later Ex fails. Collect the notifications in synchronous execution and in filename/option/I/O completion continuations, and return them before subsequent Quit or file Effects. Keep SetClipboard snapshots in operation order and use structured success rather than message strings. Revisit for native counterexamples involving line ranges, cursor, registers, undo, or chained Ex.


## Ex Line Movement, Copying, and Mark Reordering

Checked native ex_docmd.c:ex_copymove, ex_cmds.c:do_move/ex_copy, and get_flags. The 13 full-state probes (/tmp/rust-vim-probe-transfer.py, transfer-probe.json, transfer-probe-corrected.log) showed that real moves carry marks attached to the lines, and moves to the immediately preceding/following position keep text intact and move only the cursor. The original undo key sequence had an extra final Enter, so it was unsuitable as evidence for undo alone. Reran with the main sequence and trailing action separate.

Add MarkPolicy::Move to core because a move differs from removing marks on deletion. On execution, remap marks on source and intervening lines to their new line positions. On undo, pass 2 LineChanges corresponding to native insertion and deletion into the existing UndoTree. Include lowercase/uppercase marks, previous context, and operation marks in full-state comparisons. engine obtains ByteText only for the target lines and combines insertion and deletion in one Transaction. The initial replacement of all intervening text caused unnecessary copying for distant destinations. Use insertion and deletion of the affected lines, as native Vim does. Keep text, raw bytes, and version updates within core, and preserve registers.

Add parse_address for destinations using existing Cursor address grammar, sharing numeric/current/last/mark addresses and offsets. Search addresses remain pending M3 regex integration. Native Vim ignored extra text such as extra after the destination and still executed, so correct the new test's assumption that extra arguments are errors. Keep the same case as a test of successful text and state, and accept p/l/# display flags. Single-line display handles default Tab width 8, control/raw-byte display, trailing $ for list, and line numbers. Revisit for native destination, overlap, mark, undo/redo, or display counterexamples.


## Vim Regex AST and Snapshot Scanning

Pin the specified regex-cursor 0.1.5/fancy-regex 0.20.0, parse the user pattern into a Vim AST, and emit it for each engine. Disable regex-cursor's ropey feature and adapt borrowed UTF-8 chunks from core to Cursor. Avoid joining the whole rope. Only backreferences and lookaround use an owned string per line with a backtracking limit. A combination that consumes multiple lines is a compile error instead of silently truncating. Implement default word boundaries, with changes to iskeyword still pending.

Native 8.2.3995 regexp.c/read_limits and observations confirmed that reversed repetition bounds are swapped and \c always takes precedence over \C within a pattern. Built-in classes and POSIX names are unaffected by ignorecase. Only literals and ranges inside sets are case-folded. Use named captures for report-boundary markers so Vim's \1–\9 numbering stays intact. Error positions are byte offsets in the source pattern, independent of transformed token numbers.

In 7 native buffer search examples for Visual mode, leading \%V checked only the start, and trailing \%V checked only that position. Always requiring both start and end inside the selection differs from native behavior, so generate lookbehind representing selection positions and pass it to fancy-regex. Reject post-filtering matches because it loses valid alternatives at the same start position. Require UTF-8 boundaries for selection endpoints and search start. The public API returns consumed and reported ranges separately without implicit line or character-count conversion.

The differential oracle normally uses matchstrpos/matchlist, and uses buffer searchpos for smartcase and Visual. A counterexample confirmed that matchstrpos ignores smartcase and Visual, so the oracle does not duplicate Rust's checks. Revisit for native counterexamples involving magic, character classes, reporting boundaries, selection positions, or engine agreement. Unsupported syntax, iskeyword changes, and search/Ex integration remain implementation work outside intentional differences or items awaiting human verification.


## Ex Search State and Resolving Ranges in Filename Continuations

Connect the regex library to engine's search_address. Editor uses the existing search register value as the sole pattern and stores search direction. A probe with 18 examples (/tmp/rust-vim-search-address-probe.json) confirmed native behavior retaining a new value on no match or compile error. Ex returns a pure RangeSpec, and shared lookup/resolve delegates marks and search to engine. Search itself does not temporarily move the cursor. Apply semicolon and per-operation cursor rules. Also search for a subsequent match on the same line when an ordinary match was skipped and \zs reaches the next line. The search UI and asynchronous highlighting remain separate work.

Checked pinned native search.c:do_search and ex_docmd.c:get_address. do_search clamps the first search offset to the valid range, then get_address applies subsequent offsets. Checking their sum in one step does not match. Address stores the first adjacent search offset and resolves it separately from the total offset. A first offset separated by whitespace uses ordinary get_address validation.

Use skip_regexp_ex rules for search delimiters and skip_range rules to prescan command names. A probe of 7 native cases (/tmp/rust-vim-search-delimiter-probe.json) confirmed that only \? outside a set is removed and that an unquoted delimiter within a set causes E492 after a successful search. The original single set-aware scan conflicted with observations and skip_range, so retain 2 separate scans. Even when the pure parser rejects a command, execution first applies state changes from resolvable addresses.

Re-evaluating the original search after filename expansion can produce a different range when semicolon changes the search origin, as in ?pattern?;/pattern/. Resolve the range for read/write/wq before filename processing and replace only the range of the pending command with numbers. Preserve PathBuf, input source, and original : register in the existing separate fields. Putting rv-ex range types in engine would change the dependency direction, and generic continuation metadata is unnecessary here. Revisit for native counterexamples involving search order, search history, offsets, semicolon, asynchronous continuations, or undo.


## Normal Search Input, Repeat, and Synchronous Scan Memory

Reuse command_line for Normal/Visual search and store direction, operator, register, and count in SearchInput. The input field kind supplies the prompt to the view, avoiding embedded mode state in Mode or the string. Keep Command Copy and let only the history Change own the search string. Leave the change record pending during input, then record the successful edit and inserted text as one dot repeat. Replaying the last search pattern alone would fail to reproduce the original change after a different search.

Pinned native normal_search/nv_next/do_search/searchit and incl/decl, along with probes of 8 and 7 cases (/tmp/rust-vim-normal-search-probe.json, normal-search-offset-probe.json), verified start/end offsets, repeat search, numbered registers, Visual mode, and leaving the cursor uncommitted on failure. Character offsets skip NUL on nonempty lines and keep empty lines as positions. Preserve the retry when non-wrapping n/N returns to the same cursor. Move pure set and delimiter scanning from Ex to engine so both real callers use the same rules. For Ex range resolution, retain the public API as a wrapper and use an internal callback receiving Address to pass the first search offset into shared state.

The initial all-matches array was rejected after /. on 1,000,000 characters exceeded a 30-second deadline in debug. A scan retaining only candidates matched full native state near the beginning in about 0.05 seconds with peak RSS about 12.5 MiB. A search from the end still exceeded 10 seconds, so measurements isolated the cause. 10k find calls took 27.3ms, 30k byte_to_pos calls took 305.4ms, and 10k line_content calls took 129.6ms. Position conversion and line retrieval dominated. Reusing line byte boundaries brought the same 1,000,000-character end search to 2.53 seconds/12,548 KiB with full native state agreement. These are debug diagnostics. The M5 release performance criteria still apply.

The pinned source also confirmed that regex-cursor Input::move_to advances through chunks from the beginning. Start Cursor at the chunk of the requested position. Retain existing backtrack and verify anchors and word boundaries requiring prior context, captures crossing chunks, and EOF positions. 4 native examples also confirmed the distinction between live Visual and saved linewise regions. Revisit for new native counterexamples involving search, offsets, change repeat, positions, registers, or marks, and for reproducible regressions in memory or scan time.

## Checking the Regex AST Depth Limit at the Root

A cargo-fuzz seed run showed that depth checks only during atom construction miss a final packed Sequence/Alternative that adds 1 level and exceeds 128. Initial seed 15 adds a character to an atom at the limit, producing a root Sequence. The fuzz target's depth invariant exited 77, and the ordinary regression test using the same input also failed. Check the same limit immediately before public parse returns the root. Keep per-atom checks to prevent excessively deep intermediate structures. Accept a noncapturing group at depth 128 and reject an example reaching 129 through a root Alternative. Preserve the seed and limit. Revisit for new counterexamples involving deep construction, destruction, or error positions.


## Parser Fuzzing Tools and Run Records

Manage cargo-fuzz through fuzz/Cargo.toml and a separate lockfile, outside ordinary workspace dependencies. Pin the observed cargo-fuzz0.13.2, libfuzzer-sys0.4.13, and nightly-2026-11-06. Keep the root Cargo.lock and product dependencies intact. Regex coverage targets parse and public AST limits. Ex coverage targets parse_line/parse_address and range structure. Search execution and I/O are outside these fuzz targets. Validate input with from_utf8 before passing it to an API that takes UTF-8 str.

The runner rejects settings under 30 minutes and requires at least 1800 seconds in libFuzzer's Done line for success. cargo-fuzz lacks --locked, so use cargo metadata --locked before execution and compare the separate lockfile hash afterward. Record duration, seed, maximum input, RSS, per-input deadline, and source hash, and add the initial seeds to the runtime corpus. Preserve existing corpus entries and inputs that reproduce failures. On overall timeout or interruption, stop the owned child process group so no child is left orphaned.

Without authorization to run CI externally, create the job and record local results from the same runner. External verification of the nightly workflow can be marked awaiting human verification after the corresponding local verification passes. Keep in-progress 30-minute runs and unfinished parser fixes under implementation. Revisit for unreproducible failures, incorrect timing or exit detection, unintended corpus/lock changes, or changes to parser specifications.


## Full-Text Search Highlight Results and Virtual End of Line

Before connecting full-text scanning to a worker, put scanning and rendering-area types in I/O-free rv-regex. A Vec of match Ranges uses several times the text's memory for dense matches such as `/.`, so use a bitset over text byte positions and EOF. The bound is about 12.5 MB per 100 MB of text. The view renders multibyte Unicode, Tabs, and control characters by intersecting graphemes with match bits. The EOF and end-of-line LF bits are used for virtual spaces. Accept allocating about 1/8 of the text size even for sparse matches. Revisit based on measured memory use in large sparse buffers.

Vim 8.2 match.c:next_search_hl confirmed that c in default cpoptions resumes from the reported end of a nonempty match and advances past the character at the reported position for an empty match. An empty match highlights 1 Unicode character or 1 end-of-line cell. Actual screen comparison showed that \n also highlights the last line's end, so add a virtual LF to SnapshotCursor only for rendering scans. Avoid copying or joining the underlying rope, and disable the virtual LF for ordinary find. Discard matches on the nonexistent next line after the virtual LF. Compare highlighted byte positions using native screenattr for 79 cases including EOF, multiline, Visual, and case handling.

Check cancellation through a caller-supplied predicate before and after each find. Cancellation returns no partial result. Interrupting a single find is outside the guarantee. Future workers must match the current request and snapshot version before applying results to rendering. Worker integration, options, input preview, and rendering remain open at this stage. Revisit for Vim screen counterexamples and measured cancellation latency or request coalescing behavior.


## hlsearch Worker Ownership and Stale Response Rejection

engine handles requests and responses through the existing Effect/Event boundary. Reevaluate outside Editor::handle so changes to text or options are picked up from key processing, Ex resumption, load/save responses, and other paths. After direct public operations, the getter also checks current text and settings and hides stale maps without waiting for another event. Keep request state on completion or error while the request stays the same, avoiding a rescan loop after each response. Match ID, buffer/window, snapshot version and shares_text, pattern, case settings, and any required Visual range. Version alone can coincide across buffers or after a reload.

The executable owns 1 SearchService. A Mutex/Condvar replaces the waiting request with the latest 1, and an AtomicU64 generation cancels an active scan. This avoids unbounded channel requests and per-key threads. Keep only 1 running and 1 waiting request. Verify cancellation during scanning, replacement of the waiting request, cancel clearing it, and Drop cancellation and join with controlled scans and channels. engine matching rejects post-notification races. Shutdown can wait for a single find to return. Revisit the regex layer if scans need finer interruption.

An hlsearch failure belongs to the asynchronous rendering request and leaves synchronous search or Ex diagnostics intact. Pass maps through Arc to avoid duplicating large bitsets. Give Search lower rendering priority than Visual and use black foreground on yellow background at the terminal boundary. Preserve crossterm's existing respect for NO_COLOR and explicitly set the color terminal conditions in vt100/pty tests. incsearch previews must avoid updating the saved pattern while typing, so they remain open beyond this hlsearch state implementation. Revisit for stale responses, request or memory buildup, native rendering counterexamples, or measured shutdown latency.


## incsearch Input State and Search Reuse in the Worker

Store the input start in SearchInput, keeping the preview cursor separate from the search origin. Return to the origin and reevaluate on each input change. Enter also searches synchronously from the origin to commit operator/offset/previous context. Preview leaves the search value, direction, and previous-context mark intact. Request identity includes current input, previously saved pattern, count/direction/wrapscan, and original Visual selection. Matching text and settings alone cannot make an older input's result or a cancelled response current.

Reuse find_search_match ranking from synchronous search and have it also return the selected range. The executable worker constructs an independent temporary Editor, but Buffer::from_snapshot shares the same rope and raw-byte Arc without expanding them into a string. The new buffer starts version and undo at 0, and request matching uses the original snapshot version and shared text. core tests cover sharing, raw bytes, independent edits, undo, and preservation of the original. SearchFailure distinguishes no match from compilation or execution errors.

Pinned Vim ex_getln.c/search.c/drawline.c showed that SEARCH_NOOF preview omits the final offset while retaining comparison with e and the character-offset adjustment in advance. Apply normal offsets for intermediate chained searches. Put the cursor at the end of the selected match, normalizing the end of a Normal mode line to its last character and allowing the NUL position in Visual mode. Render the Visual region through the reported start position. Full-text \%V highlighting uses the Visual range at render time. Empty matches have different rendering areas at the start and end of a line, so ordinary hlsearch empty-match coloring is unsuitable.

preview_started distinguishes the initial empty prompt from input emptied by deletion. Highlight suppression for an empty alternative follows native empty_pattern suffix rules rather than checking mathematically whether an AST matches the empty string. Reuse the v/V magic state from delimiter scanning and preserve native m/M behavior, which leaves that state intact. Return full-text highlights for a valid new pattern even when a count fails partway. Revisit for native comparisons of partial input, confirmation, and cancellation, stale result application, or perceptible preview latency.

## Rendering the Logical Visual Range and Hardware Cursor

Following native drawline.c noinvcur, keep Visual cells in the logical Frame and derive a separate terminal display_style. The cell under the cursor uses its pre-inversion style such as Normal or Search. When the cursor is in the command line, render the buffer's Visual selection as is. Even when the text and logical style are identical, send a diff if moving the cursor changes the actual output style. Keep existing logical selection tests and use vt100 to check color and inversion at both the old and new cursor.

The new input comparator captures the full styles through native screenattr and compares them with Rust's Frame.display_style. Vim resolves Escape with ttimeoutlen=10 to compare with Rust receiving decoded Keys. Save state in a timer callback, exit with qa! from that callback, and drain the pty to verify normal exit. This keeps observation from blocking on cleanup keys during search or Visual mode. Retain all observed values and cases.


## The iskeyword Character Table and Shared Character Classes

Move the existing word_class table to core's character.rs to keep regex from acquiring a reverse dependency on engine, and re-export the public engine word_class. A binary comparison verified identical results on all 1,112,064 Unicode scalars before and after the move. Then fix the existing Latin1 defect separately. Native @ includes cased letters and excludes ª/º, which Rust is_alphabetic includes. It includes µ. Retain the explicit default range 192-255. Across all scalars, the fix changes only 170/186 from class 2 to 1. Compare all registers and marks for 48 native motion/edit/text object/Visual cases as well.

KeywordSet uses a Latin1 256bit table and applies numeric, character, range, and exclusion entries in order. Read commas as value characters where applicable before processing separators, without an unconditional split. @-@ is literal @, while @ alone expands to cased Latin1 characters. Reject NUL, values at least 256, reversed ranges, trailing separators, unconsumed characters, and overflow. Return the UTF-8 byte offset of the failed item's start. Values at least 256 cannot be listed in iskeyword and follow Vim's fixed Unicode classification. Expose contains and class separately. Whitespace remains class 0 even if included in the table.

Native let &iskeyword rejects invalid values without an exception or v:errmsg and keeps the previous value. try/catch alone cannot verify success. The comparator also checks the option string after assignment. The let versus setlocal differences for 0/256/trailing comma/Japanese text are in a separate probe, confirming setlocal fails with E474. Compare acceptance of 762 lists, then membership/class for 269 code points for each accepted list. Settings UI diagnostics and local ownership remain future work.

This stage completes only the shared character table and classification, with regex CompileOptions and boundary conversion next. Local options remain in M4 as the user specified, and the overall option check stays open. Additional probes of kanji→hiragana/kanji→katakana/ASCII→emoji boundaries found that 5 of 6 cases differed with default Rust word boundaries. Native NFA_BOW/EOW also checks class changes, so a Unicode word-character predicate alone is insufficient. Correct the design's simple default mapping and leave translation to precise position conditions as the next implementation task, outside known intentional differences or items awaiting human verification. Revisit for native table/boundary counterexamples, measured boundary conversion time/memory, or a reference Vim update.

## Rope Scanning for Word Boundaries and Modified Character Tables

Pass KeywordSet to CompileOptions. For default word boundaries, evaluate WordStart/WordEnd in regex-automata's public Thompson NFA using Vim's classes on both sides. Use the types and transitions exposed by regex-cursor without duplicating its parser or NFA generator. Ordinary patterns with no boundaries retain the existing meta engine. Even with default values, Rust's Word Boolean cannot represent transitions between Japanese text and emoji.

Generate lookaround character classes by character category for single-line patterns with a modified table and for patterns with existing explicit backreferences or similar constructs. Keep only the generated boundary subpattern case-sensitive so ignoring case does not change table membership. A modified table combined with newline consumption uses the same NFA on the rope, preserving the line-by-line fancy limitation. Combinations of explicit backreferences or similar constructs and newline consumption remain rejected. Record the minimal added path in the design. Local option ownership/UI remains in M4, separate from completion of this library API.

Put the 290 pinned Vim utf_iscomposing intervals into core and share reg_prev_class/utf_head_off rules for traversing back to the base character. Do not set boundaries inside combining sequences. A combining character at line start acts as its own base. The NFA traverses back over the combining sequence before the start position across chunks, then retains the base class. fancy uses variable-length lookbehind for a noncombining base or line-initial character followed by combining characters. The default feature set of fancy-regex 0.20 supports variable-length lookbehind and avoids expanding input-dependent lists of positions.

In repetitions that return to an empty match, include captures from the last empty iteration in Vim's result. The NFA epsilon closure tracks ancestors being explored and provenance for pending branches. When it returns to an empty cycle, pass the latest captures to the cycle's pending exit and stop the cycle. In fancy, put an always-true position assertion inside nullable repetition so partial delegation to the linear engine cannot lose the last empty capture. Preserve linear NFA scanning with respect to input length and the existing fancy backtrack limit.

Prepare input lines for the comparator using Python string splitting. Vim split() uses a regex. A combining character directly after a newline prevented the expected LF split in a counterexample and changed the buffer comparison input. Keep the cases and fields and pass identical lines to the actual native buffer. Revisit for pinned Vim boundary/capture counterexamples, NFA time/memory, or a reference Vim update.

## Character Class Rejection Rules and Native Lexical Boundaries

Numeric escapes within character classes, equivalence classes/collating elements, and ranges with newline endpoints remain unimplemented and must be rejected instead of interpreted as ordinary characters. Verify under 5 magic states alongside the existing rejections of external % constructs, option-dependent classes, atomic/bounded lookbehind, and syntax-only captures. Avoid blanket rejection of unknown escapes. Keep character semantics where native Vim treats an escape as a character. In classes specifically, escapes outside REGEXP_INRANGE/REGEXP_ABBR retain the backslash, and \0 outside a class is an ordinary 0.

Closing-bracket scanning follows pinned Vim's skip_anyof and distinguishes initial ]/-, escapes, ranges, 19 POSIX names, and single-scalar equivalence/collating elements. Determine the end before semantic analysis and keep the existing literal fallback for an ordinary unclosed [ in searches. In a form such as a-[:digit:], range scanning skips the inner [ and takes the inner ] as the endpoint, leaving the outer ] as an ordinary character. An unfinished range's hyphen immediately before a named class does not belong to the class, matching native behavior. Interpreting all POSIX classes before consuming the last ] would change native boundaries.

[\n] adds line boundaries only to positive classes. Negative classes exclude line boundaries. If an otherwise empty positive set contains only line boundaries, emit Literal LF to avoid invalid empty-set backend syntax. Native Vim interprets \n followed immediately by a trailing hyphen as an in-buffer NUL instead of a line boundary. Preserve the set of NUL and hyphen in this case. Keep the existing \_ rule that adds line boundaries even for negative classes.

The pinned 8.2 NFA emits a backslash-escaped non-ASCII scalar once, then scans the same scalar again because its length differs from that reported by old_regparse. \é matches éé and fails on é alone. In \é\+, only the second é repeats. C source nfa_do_multibyte and an independent native probe confirmed it. Represent the fixed reference behavior with 2 Lexer Atoms without approximating it as a single Rune. Escaped ^/$ in VeryNoMagic are anchors regardless of context. Repetition counts accept only ASCII digits and commas, so Rust integer parsing must not extend Vim's numeric grammar to +1.

Native capture observation normally uses a substitution callback, but substitution rejects an unclosed [ more strictly than search. In that case, confirm the start with searchpos in the actual buffer, obtain the range and all 10 captures from matchstrpos/matchlist on the same single line, and compare the start too. Record native Vim's virtual final LF as an explicit LF in the driver input that reads a raw Snapshot. Use SOH as the substitution delimiter because no pattern contains it, avoiding re-escaping # and changing nomagic classes. The 1,765 supported cases match native Vim in all fields. The 280 rejection cases check explicit Rust errors and do not count native acceptance of unimplemented syntax as a match. Audit remaining patterns involving Unicode combining characters or raw control characters next. This comparison alone does not close the unsupported-syntax check. Revisit for pinned Vim lexical/capture counterexamples, a reference version change, or implementation of unsupported constructs.

## Raw LF in Search Patterns and In-Buffer NUL

Following Vim's NL-used-for-Nul, map raw LF and NUL pattern scalars to Snapshot NUL, distinct from the line boundaries created by escaped \n or positive newline classes. Use the same mapping for ordinary literals, unknown escapes, and literals in collections. Determine reversed ranges using Vim's internal character order (file NUL is NL=10). Split ranges crossing 10 into values below 10, Snapshot NUL, and values above 10. Simply replacing endpoint 10 with 0 would incorrectly include 1–9 or drop NUL. Raw LF with backreferences or lookaround searches in-line NUL and must not be rejected as newline consumption.

Retract the previous section's reduction of a positive set containing only a line boundary to Literal LF. That would make Parser interpret ^ in [\n]^ as an anchor after a newline and $ in $[\n] as an anchor before a line boundary, losing their literal meanings. Keep the set as Class. Emitter represents an empty positive set with an always-failing character class and adds the line-boundary alternative. This preserves AST context and avoids invalid empty-set backend syntax.

Passing NUL directly in JSON to native Vim loses subsequent characters because Vim String cannot represent it. Record native comparison input separately from the original Rust strings and map NUL in patterns and in each buffer line to NL in advance. This matches internal representation for actual files/input. Split the text into lines in Python before the conversion. Retain the submatch(n,1) line array for all 10 captures and decode NL within an element as file NUL and boundaries between elements as line breaks. Joining submatch(n) before conversion cannot distinguish them.

searchpos with c can omit the line boundary of the first empty line. For this control corpus, prepend an empty sentinel line, search after it with nW without c, and use substitution over 2,$ to observe only the first match in the actual text. Subtract the sentinel's 1 byte from positions and compare against a raw Snapshot containing the actual text and its final virtual LF. Preserve both native and Rust inputs in the artifact. Keep constructs whose meanings change with the sentinel, such as start-of-file, line numbers, or marks, out of this corpus. It does not replace their existing verification. Revisit for native control-character/line-boundary counterexamples, changes to the buffer raw-byte model, or a reference Vim update.

## Atoms That Consume Combining Sequences and Shared NFA Steps

coding-plan chose to add composing atoms to the AST and evaluate empty captures in the existing public Thompson NFA as position conditions. Distinguish ordinary literals, composing atoms allowing reordered or additional composing characters, and dot/collections consuming entire sequences. Text normalization changes positions and captures, a simple meta post-filter loses alternatives at the same start, and routing everything to fancy breaks newline and linear rope scanning contracts. Extend WordNfa, which already evaluates class-dependent Look conditions, using its existing parser and NFA generator. Scope covers atoms, captures, and their comparisons. Ex substitution/global/mappings and the nonlinear counterexamples below remain open.

A composing atom has an arbitrary or specified base and a set of required composing characters. As in Vim's NFA_COMPOSING, check membership among the first 6 scalars after the base without counting duplicates. Consume the entire sequence, including any beyond 6. After dot/collection, the match cannot end inside the sequence. A whole match also cannot end just before a composing character except at line start. If an ordinary literal is captured and dot consumes the rest, retain the behavior where the capture includes only the base. The inside of lookbehind/lookahead ends at native END_INVISIBLE, distinct from whole-match MATCH, so do not unconditionally add the whole-match endpoint condition there.

On the linear path, assign position conditions to the start slot of named empty captures and evaluate them in epsilon closure. For fancy, emit lookaround and make those parts case-sensitive so case folding cannot widen composing character membership. A composing atom with a specified base is also case-sensitive, matching native comparisons. With default arshape=true/tbidi=false, include shaping between LAM and any of the 4 immediately following ALEF forms in sequence consumption like other composing characters. An intervening composing character breaks that adjacency. Option ownership/UI for arshape and related settings remains pending.

In pinned Vim, a successful ordinary literal also shortens clen of competing states at that input position to the scalar length. On á, a\|. and .\|a return a match from the composing character instead of a dot match from the base. Adding a composing-character star to dot alone cannot reproduce this. Test each scalar's match by passing at most 4 byte to the existing meta engine, without approximating Unicode case folding separately. Determine the shared step from successful scalar states before the first valid MATCH, and apply it to short and long dot/collection consumption and the next unanchored search start. Keep epsilon-cycle capture handling and priority order.

The meta candidate search uses a broader language that ignores position conditions, and validates starting from its candidates. If a candidate lands inside a composing or Arabic shaping sequence, back up to its base without passing the requested start byte. Standard word-boundary Look lacks Vim's character-class transitions, so patterns with word boundaries skip this prefilter. If the pattern has neither composing atoms nor nullable repetition, and the consumed candidate is entirely ASCII and ends outside a composing sequence, reuse the meta captures directly. Read chunks without joining the text. This preserves existing paths, including the simple 1,000,000-character native search comparison. The formal current release performance gate remains separate.

Manual collection pointer advances skip composing characters too, so [a]́ does not require the composing character as a separate atom. Match the pinned source's skipping immediately after collection literals, closing brackets, and \n. For an escaped non-ASCII composing character attached to the backslash, native legacy pointer length calculation emits the final UTF-8 continuation byte as a composing requirement too. That byte cannot belong to a valid composing sequence, so it never matches. Approximating it as the original literal or as 2 composing atoms loses behavior. Make the composing condition false while keeping the preceding literal state in the NFA graph, because removing it statically would lose the literal's shared step.

Keep the original 104 counterexamples. Native ranges, all 10 captures, and errors match in 3,247 cases. A separate 30-case nonlinear probe still has 8 differences combining alternatives with backreferences/lookahead. Ordinary fancy backtracking cannot represent shared steps between competing native states, so connect this to per-line execution next. Keep these as open defects without labeling them intentional or unsupported. Revisit for native priority, composing-sequence, or nonlinear counterexamples, changes to case folding or Arabic display defaults, and current performance measurements.

When a match reporting a composing character rounds to the same grapheme as the current cursor, forward search does not count it as after the cursor. In find_search_match, determine the end of the current grapheme once per count and compare reported positions inside it as the current byte. Preserve e offset endpoint comparison and the actual reported range. Thus even if /a\|. reports the composing character of á, search advances to the next character like native Vim. Avoid per-match whole-line copying or boundary recomputation. Add 24 cases including edit/operator/Visual/repeat to the existing 176 and compare full state and original file bytes for 200 ordinary search cases.


## Shared Input Steps and Deferred Assertions on Nonlinear Lines

Connect existing WordNfa to line-based execution to fix the 8 counterexamples among 30 nonlinear cases left by the composing-atom work. Scope is M3 regex execution and comparison, with Ex substitution/global, mappings, settings, and M4/M5 kept separate. coding-plan/debug/implement confirmed that ordinary fancy backtracking cannot reproduce clen changes caused by competing scalars. Avoid text normalization or post-match filtering. Use the NFA to coordinate execution only on lines with composing characters or default Arabic shaping, and keep existing fancy for other lines. Add no dependencies and retain the compile-time rejection of newline consumption mixed with explicit backreferences/lookaround.

For a backreference, reproduce the actual line's captured ranges in fancy named captures with lookahead from line start and variable-length lookbehind to the current position, then match. An unset reference is empty, as in pinned Vim. Cache only the last 1 expression to avoid retaining unbounded compiled expressions for capture environments. Pass bytes consumed by the backreference into a deferred state equivalent to NFA_SKIP. A higher-priority state can set a capture offset using the clen it saw before a lower-priority scalar shortens actual advancement, so separate the position used to evaluate a state from capture offsets. Pinned 8.2 NFA logs confirmed this ordering explains why \(a.\|.\)\1 does not match áá. Diagnostic debug builds used only copies of existing source in /tmp, and expected values came from the normal pinned Vim.

Lookaround children use the same NFA generator and end at an equivalent of END_INVISIBLE. Lookbehind seeks the first success ending at the requested position. Register names in a declaration branch that does not execute so child numbered captures can pass into parent slots. Deduplication in the coordinator distinguishes paths with the same state but different captures, deferred assertions, or capture offsets. Preserve detection of empty repetition cycles and the final empty capture. Nonlinear nesting shares the parent's remaining execution budget. Apply the existing limit to fancy matching itself too.

Evaluating all assertions immediately changes capture results compared with native Postponed Invisible Match. Follow pinned failure_chance/match_follows and evaluate deferred children at consuming atom boundaries. Preserve the copy order in which a deferred child also clears earlier unset captures. Copy numbered captures from positive assertions but skip \zs. A later fix confirmed \ze should be copied only on immediate evaluation. Represent match_follows's special traversal of composing atoms with metadata at atom starts and ends, avoiding inference from internal Unicode byte transitions.

The comparator sends native Vim unmodified text starting at the first line. An independent native run confirmed that adding the control comparator's empty sentinel line lets lookbehind move to a previous line and changes captures, so omit it in the nonlinear comparator. Keep all original 30 counterexamples, full ranges, 10 captures, and errors while extending magic states, case/smartcase, Arabic, nesting, empty references, character tables, and Visual selection. Passing Visual byte positions to cursor() clamps composing characters back to their base, so establish the v kind and then set the exact byte on selection marks. Confirm with getpos that native positions match the selection range sent to Rust. Sending all 1,506 cases in a single driver call hit the 60-second total timeout even though individual cases took under 0.4 seconds each. Run all cases in batches of 150 with the same 60-second limit, keeping the cases and performance targets. Revisit for native state priority, capture copying, or resource limit counterexamples, differences between generated metadata and pinned Vim optimizations, current release performance, and reference Vim updates.


## Same Execution Order for Observable Captures on Noncombining Lines

After the composing-sequence fix, the existing fancy path still produced different captures from native Vim on ASCII lines. On aa, \(\(.\)\@=.\)\1 clears the outer capture through deferred lookahead copying, so the whole pattern matches only a. On aaaab, \(a\|aa\)\@<=b uses the first successful lookbehind, so the capture is aa. Both failures were reproduced in native Vim with actual text from the first line and in 2 tests written first.

ASCII contents do not change that ordering, so pass nonlinear patterns with captures or \zs/\ze through the same coordinator on such lines. Keep whole-pattern fancy execution only for lines without captures, reported positions, or composing sequences. Reuse the existing VM, parser, and dependencies, and retain per-line execution and limits. Keep the original 1,706 cases and add 77 ASCII cases and 3 composing-character reported-position cases. Compare full ranges, all captures, and errors for deferred copying, lookbehind selection order, empty/unset references, report positions inside lookahead, and repetition. Revisit for new native priority/capture counterexamples, existing comparison failures including altered character tables, and measured execution limits and performance.

Deferred \%(..\ze\)\@=. matches only a on abab, while immediate \%(ab\ze\)\@=. reports ab. A test written first and native observation confirmed the mismatch. In the deferred path, which only calls copy_sub_off, do not copy \ze. Preserve the existing exclusion of the reported start. For both, verify the actual consumption range 0..1 separately from the reported range.

Using the maximum declared capture number to bound deferred copies also clears parent captures unused by the child's selected alternative. Native Vim preserves the outer capture when matching \(\%(\(b\)\|.\)\@=.\)\1 against aa or áá, as confirmed by a regression test written first and native observation. Copy through the last successful child capture slot that has a start or end set. Retain both unset and set branches in 15 ASCII and combining-character cases.

## Separating Composing-Atom Evaluation Positions and Capture Offsets

2 regressions for ordinary dot showed that when a lower-priority scalar shortens final clen, the capture placed by the preceding dot was shortened too. Widening capture values after the match was rejected because character classes and NFA_COMPOSING membership checks have the same issue. The pinned NFA evaluates atoms in state order and sets the next state's offset using clen at that moment. Later scalars change actual input advancement.

Reuse the backreference deferred state for dot, character classes, composing atoms, and line boundaries. Assign an atom's matcher and required composing characters to a named empty capture and pair its end on the same public Thompson NFA. At runtime, suspend the state at atom start, test the condition against clen as determined by preceding scalars, and place the successor after the final shared step. Capture offsets retain the value at evaluation time. This shares atom consumption between the linear path and nonlinear coordinator without another parser, NFA generator, or VM.

Keep the original regex body for meta candidates, while execution jumps to the corresponding atom end. The candidate language is deliberately broad. Composing atoms must also allow candidates consuming only a scalar. Keep the existing safe conditions for the ASCII fast path. Preserve line-based backreferences/assertions, existing bounds, I/O-free core/engine, and the existing corpus. Substitution/global remain separate. Compare full native ranges and captures for the 3 initial counterexamples, reversed state order, alternatives requiring composing characters, and captures containing newlines.


Use Token to distinguish a raw leading star from an explicit operator. When converting it back to a literal, first check that the source immediately follows it with a composing character before merging. Do not merge composing atoms generated by a subsequent dot or requirements generated by escapes. Use the same source check for existing ^/$ reinterpretation.

The public NFA shares capture slots across copies of bounded repetition bodies, so an atom's end cannot be looked up by slot alone. At compile time, traverse the body from each atom start state, locate the first corresponding end-slot state, and store it per state. Stop within the atom and use visited tracking to terminate repetition cycles. A body repeated 0 times disappears during NFA generation, so register only guards present in the generated name table. Tests written first confirmed the actual mismatch and panic before both fixes.


## POSIX Whitespace Classes and In-Buffer NUL

Pinned native NFA_CLASS_SPACE matches internal codes 9–13 or 32. File NUL uses internal code 10, so the NUL restored to Snapshot belongs to [:space:] as well. Direct use of Rust's POSIX class omitted that 1 character and wrongly admitted it in the negated class. Confirmed with 2 tests written first and 5 independent native cases.

Add Snapshot NUL to space membership during existing class generation, then construct negation or union. Ordinary \s keeps the existing space-and-tab rule. Leave the parser and AST intact. Compare all 12 POSIX classes across ASCII controls, NUL, composing sequences, and 5 magic states against native Vim to verify effects of the shared generator.

## Finite Lookbehind Width and Failure Probability Metadata

In pinned native nfa_postprocess(), a known positive maximum lookbehind width selects immediate evaluation if follows*10 < inside. An unknown or 0 width defers if the following expression can fail. The old implementation always used unknown and disagreed on captures and reported endpoints on aaa. 2 tests written first failed and passed after finite-width detection.

Only the distinction between positive and unknown maximum width is needed here, so inspect consumption and maximum split depth in the existing AST. Native nfa_max_width() increases depth only for splits and returns unknown beyond 4. Combine paths for sequences, left-associative alternatives, and finite repetition. Backreferences, newlines, and unbounded repetition have unknown width. Narrowing the lookbehind scan start from this information is outside this change.

The 96 independent cases initially had 26 mismatches, then 10 after the width fix. Causes were treating child program end as a whole MATCH with failure probability 0 and failing to distinguish a public flat Union from adjacent native splits. Native invisible end is 50 and adjacent split is 1. Retain end probability on the guard and use 1 when public Union represents multiple splits. After adding regressions, 6 mismatches remained.

In the remaining 6 cases, native failure_chance() assigns 50 to reported-position ZSTART/ZEND, while they had been traversed as ordinary empty captures. Also native Vim expands a{0,4} to a?a?a?a?, unlike the public NFA generator. Save the pre-transformation probabilities for both in guard metadata. The guard itself succeeds without changing consumption or capture positions. Regressions written first and all ranges, captures, and errors in 96 native cases matched after the fix. Reuse the existing NFA generator and execution VM.

## Using Original Pattern Width for the Lookbehind Scan Window

Merely knowing whether width is finite, as fixed in 704c93d, still differs from native Vim for lookbehind spanning 2 long composing sequences. Native Vim backs up by the estimated maximum byte count, adjusts to the base with mb_head_off, and searches only from there. With 40 composing characters each after a and b, the estimated width of 2 dots is 42, landing in the sequence 2 and excluding a start in the first. A test written first and 6 independent native cases reproduced the discrepancy.

Store the byte width before deduplication in AST Composed and the width native Vim recognizes from the original notation in Class. Continue normalizing membership requirements. Dot and general collections use the fixed MB_MAXBYTES of 21, recognized built-in classes use 1 or 3, and literals use UTF-8 length. Escaped composing characters store the same emitted length from the legacy pointer as pinned C, including reads from a byte inside the source. Compute the sum or maximum for the whole lookbehind within the existing split-depth limit of 4. Unknown or 0 starts at line beginning. For a positive width, back up by that many bytes and adjust to a UTF-8 boundary and the combining sequence's base. Both immediate and deferred evaluation use the position and width at the time of deferral. Text remains line-based and uses the existing NFA and execution limits.

All ranges, captures, and errors matched in 646 independent cases and 14 cases covering escaped/class source spellings. Unit tests also retain the source width of duplicate composing characters and distinct widths of [a-z] versus [a-b]/[:alpha:]. Keep the existing 1,909 cases at the start, and add 660 to the nonlinear corpus.

A class recognition audit also found 9 differences in 16 cases adding raw LF/NUL to forms such as [0-9]. Before parsing a generic collection, pinned C recognizes range notation as a built-in class, promoting raw LF to a line boundary only in that case. Negated classes also have a line-boundary alternative. A regression test written first failed. When recognition returns unknown width with a newline, set the class's line boundary and remove character NUL from membership. Native input also maps pattern NUL to LF, so use the same recognition for that spelling. Unrecognized general collections retain file NUL behavior. Added 4,320 cases across 5 magic states, 12 forms, 3 newline spellings, positive/negative classes, surrounding positions, and 6 inputs to the existing 7,710. All 12,030 matched native Vim.

## Matching POSIX lower/upper/print to Pinned Vim's Unicode Membership

Directly emitting Named as a Rust POSIX class made lower/upper/print ASCII-only. 3 tests written first failed for the same reason as 74 mismatches in 576 independent native cases. Rust's Unicode lower/upper properties also differ. Native Vim checks whether simple toupper/tolower changes the character, includes German sharp s in lower, and excludes ª/º. Titlecase ǅ belongs to both. print uses the default UTF-8 initial character table (ASCII 32–126 and 160–255) and utf_printable's excluded intervals.

Generate dedicated regex classes from pinned Vim 8.2.3995 mbyte.c/charset.c with scripts/generate-posix-classes.py and record the source SHA256. Generation and --check use an explicit local source without network access. Store the data in rv-regex's posix.rs without changing parser/core/engine or adding dependencies. Emitter replaces only the 3 Named variants with pinned classes and adds them after ignorecase transformation of literals/ranges. Like native Vim, Named itself is unaffected by ignorecase/\c. The new classes do not apply to ordinary built-ins such as \l/\u. Keep the space class's in-buffer NUL correction.

Generated membership is lower 1,411 (619 intervals), upper 1,393 (601 intervals), and print 1,111,962 (11 intervals). The independent native script observes all 1,112,064 Unicode scalars with actual native POSIX regexes. posix-driver checks the same scalars through the actual Regex API, including the range and group0 on matches. All 3,336,192 membership checks and complete result sets agreed. The test exercises the real engines independently of recalculating expectations from C tables. Add the driver build and full-scalar comparison to CI.

Keep the existing 2,569 nonlinear cases and add 5,760 covering all 12 classes, 24 characters, positive and negative forms, 5 magic states, explicit case settings/ignorecase/smartcase for lower/upper/print, and backreferences/lookaround. All 8,329 cases matched native Vim in range, all 10 captures, and error. Rejection of unsupported syntax, other case folding, and overall regex work remain open. The 3 mismatches in 32 further diagnostics involve [a-z]\c with Kelvin/long s and case folding of a Cyrillic pair added in Unicode16. Address them separately next.

## Separating Pinned Case Folding from ASCII Built-In Classes

After 17bae66, 3 of 32 diagnostics still differed for [a-z]\c with Kelvin/long s and a newer Cyrillic pair. Pinned C handles recognized built-in classes with ASCII membership such as ri_lower/ri_upper. Characters and ranges in general literals/collections use MB_CASEFOLD equivalence. Ranges fold each original code point for comparison, so include the equivalence classes of original range members. Avoid delegating to Rust's newer Unicode folding.

Generate 1,414 mappings and 1,384 equivalence classes from the foldCase table, and retain the source SHA256 and --check. Expand a literal into a local class containing its native equivalents with case folding disabled. An unlisted character produces a class of 1 character. For collections, add equivalence classes intersecting the original Char/Range and then normalize. For recognized built-ins, add only ASCII members. Named is still added separately. Reuse the AST's original class recognition width and existing parser and NFA.

4 of 10 additional diagnostics differed because of newer Unicode folding in backreferences or smartcase with titlecase/new Unicode characters. Check candidates whose real captures are reconstructed and compared in fancy against native folding too. A unit test confirmed fancy can compare all same-byte-length native equivalents. Different-byte-length k/K, s/ſ, and ß/ẞ also failed in native Vim. Preserve the byte-length constraint from pinned C's cstrncmp/utf_strnicmp rather than removing it by normalizing the 2 strings. Preserve empty/unset references and execution limits.

Rust is_uppercase differs from smartcase for titlecase and Unicode versions. Add native upper intervals and a pure binary search to the existing POSIX generator and use it from Lexer. Compare independent native POSIX upper across Unicode, actual Regex API upper membership, and has_uppercase from parsing each character. Align only the existing parser's classification with pinned data, without another parser or dependency direction.

## Literal Fast-Path Byte Endpoints and Reference Vim

Pinned 8.2.3995 find_match_text advances from the start by the pattern's UTF-8 width. If case-insensitive matching finds an equivalent of a different byte width, the end can fall inside a scalar or past the line. Rounding to the general NFA's scalar end would change native capture bytes. Implement the same fast path over chunks for case-insensitive bare literals. Match.range/consumed preserve the native reported end, while groups[0] stops at the actual in-line capture. Match::capture safely extracts captures into ByteText, and next_start advances the scan to a UTF-8 boundary or the next line. Preserve Buffer text and Edit boundary contracts. Future substitution uses this byte capture and verifies conversion to edit boundaries.

Ubuntu's added CVE-2022-2581 patch makes cstrchr reject even valid U+00C3. Use the 8.2.3995 (patches1..3995) pinned by the Dockerfile and source data, leaving out the defect introduced by the extra patch. RV_REGEX_VIM selects the pinned build for nonlinear comparisons, and the artifact records version/path. All the same input and fields are compared to the specified reference. Retain mismatches with Ubuntu's additional patch as historical failures.

Align the feature set of the pinned reference too. A normal build lacks FEAT_ARABIC in feature.h and failed the existing 65 Arabic cases. To preserve the specified default Arabic shaping, change the Dockerfile to --with-features=big with the same pinned 8.2.3995 tag and SHA. The nonlinear comparator requires +arabic. Reverify all cases against a temporary big build from the same source and configuration. The normal build failures do not count as passes. When updating the pinned tag, revisit raw-byte endpoints and full Unicode membership against the same complete corpus.

## Incremental Search Separates Pinned Vim Byte Positions from Actual Captures

Rechecking against CI-pinned 8.2.3995 big instead of the additionally patched host produced 33 mismatches among 119 incsearch cases. Saved full fields, independent observations, and pinned ex_getln.c set_search_match confirmed that previews retain end-of-line positions. After removing Normal mode end adjustment from preview starts/ends, all 119 cases matched. Corrected old unit expectations to the pinned reference values and confirmed 4 failures before the fix. Preserve cases, fields, and verification conditions.

The old byte_to_pos conversion panicked when the literal fast path reported an end within UTF-8 or beyond the line. Store the destination, wraparound, actual capture range, and reported endpoint on the same line in the internal synchronous search result, avoiding reconversion in previews. For display, clamp an out-of-line endpoint to the end of the line. Preserve the actual reported byte inside UTF-8. Keep edit cursor boundaries and document the display-position exception during input. Enter/cancellation use the stored edit position and preserve UTF-8 constraints on core text/Transactions. Rendering and scroll measurement map the byte to its containing grapheme.

Isolated 6 additional mismatches in 24 inputs. 4 were /e ranking comparisons: pinned search.c extra_col used the first character's byte width instead of 1. A character 2 bytes or wider does not count as the same start position. Skip the whole character for comparison. The remaining display differences for combining characters occurred because the Rust comparison driver treated char_indices as 1 cell per entry while native split(,'\zs') grouped composing characters. Have the driver read the actual Frame by grapheme. Keep all comparison fields.

Additional ordinary search comparisons found previous-context mark differences for n/N after /e+1. Pinned nv_next retries with count+1 on success at the same position, and normal_search calls setpcmark for each success, so the mark includes the success before the retry. Operator edits still commit 1 time at the end. Pinned inc/incl/decl and utfc_ptr2len also advance through composing characters together. Align character offsets with the default cursor grapheme unit without moving inside a sequence and clamping afterward. Include composing characters when comparing the width of the starting character.

## Separating Starting-Candidate Byte Comparison from Ordinary Unicode Folding

After 01197d3, 22 of 60 independent cases still differed. With initial k/s in captures, repetitions, or alternatives, native nfa_get_regstart/cstrchr searches ASCII bytes when there are no active states and uses Unicode folding when states are already in progress. Narrowing general literal equivalents breaks k+ on kK and (kX|kY) on kKY. 4 tests written first showed 3 failures.

Derive pinned nfa_get_regstart's split depth of 4, branches with the same start, required/optional repetition, traversal of opening groups, and stopping at closing groups from the AST. Pass an initial condition to the existing NFA only when an ASCII case-insensitive equivalence class contains non-ASCII members. For other characters, cstrchr and ordinary literal comparison agree. Child assertions do not receive the parent's start condition. Reuse the parser, character table, equivalence classes, and VM.

The first fix lost the correct match on kKY. Rust's Scalar guard inspected the next input early and removed the state, while native Vim queued it first. 4 independent backreference/assertion cases reproduced the same issue. For these and early boundary/Visual/whole-match checks, retain the maximum start position of native states still in the queue and allow Unicode candidates when a live state exists on the same line. Existing guards determine actual matching and captures. After a newline, a start state on the previous line cannot authorize a candidate.

Starting the NFA from a prefilter looking only for complete matches loses preceding states that will eventually fail. Scan linear patterns with this condition from the original start in the NFA and send simple nonlinear lines to the existing coordinator. Avoid approximations through KeywordSet or character classes. Preserve the original corpus and compare added cases for native range, all 10 captures, raw bytes, and error.

After all 32,906 matched, audited the predicates handled by native nfa_regmatch again. EOL/EOW/Visual also enter the queue before evaluation instead of running at addstate. Reproduced 3 mismatches in 4 additional observations and in tests written first. Keep the same live-state information on the public NFA Look states and corresponding guards. Append 360 boundary comparisons covering 5 magic states, 3 iskeyword settings, 6 contexts, and 2 equivalence classes, plus the 4 counterexamples, after all previous inputs. Keep the 32,906 original inputs in order and compare all native fields as captured.

## 2026-11-07: Synchronous Substitution Ownership and Undo Line Ranges

- `rv-ex` resolves delimiters, range, flags, and count and passes them to engine's `Editor::substitute`. engine separately stores the last substitution pattern, original replacement, and replacement with `~` expanded. Later `:g` and `:normal` can connect to the same engine history without reverse dependencies or added I/O.
- Extract `&` and numbered captures as ByteText via `Match::capture`. Convert to original bytes, join prefix/replacement/suffix, and convert back to ByteText before passing it to Buffer. This preserves raw bytes without normalizing them to a UTF-8 string. Distinguish `\r` as a line boundary and `\n` as in-buffer NUL.
- A replacement containing newlines preserves the undo save ranges for inserting lines before the original line and then replacing the remaining original line, as in Vim's `u_inssub` and `u_savesub`. Recording only a replacement of 1 line with multiple lines loses the previous-context mark during undo/redo and restores an old position. `MarkPolicy::Substitute` distinguishes 1 text line replacement from the undo line ranges. Changing existing Text/Linewise/Move rules would affect unrelated operations.
- Searching again from the start for each line with no upper bound repeatedly scans the same later text when there is no match. Retain candidates found on later lines and end the remaining line scan once no match is known.
- Keep all 10 inputs for which pinned native Vim itself produces unstable bytes in `scripts/probe-substitute-bytes.py`. Results vary across runs, so there is no deterministic evidence of agreement yet. Track them as open substitution research outside known differences or completed corpora. Keep them separate from the 133 ordinary native matches and explicit rejection checks for expression substitution.
- Revisit if multiline matching or confirmation flags require additional rules for mark tracking and undo ranges, or if a deterministic validation method is found for unstable native inputs. Assess overall `:s` completion after verifying these open items.

## 2026-11-07: Separating Substitution Preparation from Execution

- Native `ex_substitute` stores raw replacement and flags first, validates count and trailing text, and finally stores and compiles the pattern. Failed commands leave partial state, so validating all arguments in rv-ex before a bulk update would differ. Pass raw replacement and resolved flags to `Editor::prepare_substitute` and update pattern history at execution time.
- `&` retrieves the previous flags before toggling g/c/e and applying n/p/#/l/i/I. `r` selects the pattern for the current call and is not stored in previous flags. `n` disables confirmation. A count of 0 is normally rejected. When e suppresses the error, use an empty line range and update only pattern/tilde state.
- When bare `:s` reuses the existing substitution pattern, native `save_re_pat` detects a pointer to the same slot and preserves last_idx. If a new search intervened, therefore, the substitution pattern can differ from the search register. Only a newly explicit pattern updates the search register.
- If substitution ends at its starting position, use the existing `check_pcmark` to restore the earlier previous-context position. Reuse the Ex line operator behavior without adding conditions to search, undo, or shared previous-context handling.
- Revisit when implementing interactive confirmation, command aliases, or syntax that explicitly selects a search-pattern slot. These features remain open.

- For an initial bar, follow pinned ex_substitute's first condition, which excludes a bar as a new delimiter, and observed results such as s|set nu. The parser's previous bar-delimiter expectation was wrong. Keep the same input and check empty arguments and splitting of the continuation. For this pure parsing change, preserve the old fuzz run's result and run a new 30-minute session afterward for current evidence.


## 2026-11-07: Preserving Raw-Byte Provenance in Load Notifications

- Investigation of 128 overlong UTF-8 inputs found that pinned Vim preserves the 2 bytes c0/c1 followed by 80–bf and treats them as one character for left/right movement and x. In `%s/./[&]/g`, however, the capture is re-encoded as an ordinary character. For c080, scanning stops after substituting the initial A, leaving the original c080/B. A captured c08a becomes in-line NUL, and c08d becomes a line boundary. All 128 observations are retained in /tmp/rust-vim-overlong-semantics.json. Simple normalization or using surrogate characters as expected values would fail this contract.
- First carry existing ByteText through file load notifications. Make Loaded::text ByteText and carry raw position sets into Buffer initialization without creating an Undo entry. `:read` adds newlines with ByteText instead of String formatting. A reload counts a line as changed if provenance differs even with identical surrogate characters. The public encode also accepts Into<ByteText>, with a conversion that preserves &ByteText. Existing String callers still work.
- At this stage, Root's Decoded is still String, converted to ByteText at load_file. Decoding overlong UTF-8, character boundaries, display, regex, and capture re-encoding remain unimplemented. Keep the 128 failures out of 65,792 as failures rather than passes or known differences. Reuse existing ByteText/Undo paths before adding metadata elsewhere.
- Revisit if overlong sequence boundaries and native offsets inside a byte sequence cannot be reconciled. Next, preserve actual logical characters and saved bytes separately and verify regex/substitution, including stopping on NUL equivalents.

- In the additional /tmp/rust-vim-overlong-search.json, literal search and substitution can reach B after c080, but .*B fails. Dot consumes c180, while a literal @ cannot find it. Investigate native bytewise regstart search separately from character consumption. Truncating everything after NUL or passing all regexes a normalized Snapshot would lose this distinction. The investigation informs the remaining 128-case implementation and is outside the Loaded migration exit criteria.

- Pinned native regexp_nfa.c:5626 skip_to_start passes through regexp.c:1646 cstrchr, which uses strings.c:590 vim_strchr without ignorecase. Even with UTF8, ASCII search compares lead bytes instead of decoded values, so c180 is not a candidate for literal @. Character consumption does decode it. Keep original expectations and verify this path difference next.


## 2026-11-07: Separating Overlong UTF-8 Character Boundaries from Original Byte Positions

- After Loaded carried raw bytes, Line still treated 2 surrogate characters as separate graphemes. For all 128 combinations of c0/c1 and 80–bf, follow pinned Vim's left/right movement/x/yank and treat the internal 4byte surrogate range as one character. This rule does not apply to literal À/Á and C1 characters. Verify both source bytes are raw. char_indices returns the decoded value and original internal start, and grapheme strings retain their original internal width. Preserve saved bytes and mark coordinates inside a byte sequence.
- Avoid copying the whole line for every boundary calculation. Lazily build the affected line's BoundaryLine in Buffer's OnceLock. Share the Rope and replace only overlong sequences, converting with a sparse mapping between original and projected positions. Invalidate the cache only on successful apply_raw, without changing text on failed transactions or old Snapshots. The projection is solely for boundary calculation. Search and save still use the original data.
- Pinned utfc_ptr2len also attaches subsequent combining characters to overlong ASCII controls. In /tmp/rust-vim-overlong-combining.json, independent observations adding acute to all 128 combinations matched col=2/6 for 0l/l and AB after x. For the projection, use an ordinary character of the same width in place of a control so Unicode control-breaking rules do not split the sequence. Keep the actual decoded values separately for char_indices.
- Word movement uses Line graphemes and decoded values in place of classifying surrogate characters from a String. Puts preserve original positions. On an overlong NUL, insertion position and end-of-line cursor adjustment follow native gchar_cursor()==NUL. Referenced native register.c do_put and ops.c adjust_cursor_eol. Connect Normal D, found by the additional comparisons, to the existing d$ operation with count/register preserved. Keep new inputs in the comparison.
- scripts/differential-overlong-motions.py compares 6,920 cases covering all 128 combinations, combining characters, undo/redo, yank/put, word movement, and long-line chunk boundaries. The driver measures engine behavior after loading by passing ByteText to Loaded::text, bypassing Root decode. Preserve the original 65,792 codec diagnostics and fields of 963 full-state checks. This gate leaves overlong UTF8 loading, display, and search open.
- In /tmp/rust-vim-overlong-screen.json, native Vim draws overlong controls as 4-cell forms such as <01>/<09>/<7f>, while virtcol/wincol uses 2 cells except for NUL. Only NUL's <00> uses 4 cells for both. Carry this distinction between drawline.c and width calculation into display support. strdisplaywidth alone cannot determine display or cursor. An earlier probe returned E118 from an invalid wincol argument. Saved the trace to confirm the cause, removed the argument, and verified that all 128 results were present.
- Revisit if overlong sequences of 3byte or more, combinations with other Unicode graphemes, or display/regex support require more boundary, character-value, or original-byte rules. Verify each contract through observation, keeping unimplemented work outside known differences.


## 2026-11-07: Separating Text Rendering Cells from Native Cursor Cells

- Across all 128 sequences in pinned native Vim, overlong NUL used 4 cells for both rendering and width, while other controls used 4 for rendering and 2 for width. Also observed boundaries at 17/18/19 characters in 20 columns, at 80 columns, and on long lines. The 2-cell width at end of line gets 1 extra leading cell, which also affects the desired column when moving to the next line. Neither strdisplaywidth as the sole rendering width nor the 4 rendered cells as the desired column reproduces this.
- Engine text_cells uses original-byte provenance to return character width and leading cells. View's Painter and index Point keep rendering positions distinct from cumulative native cells. The cursor origin between lines also advances by the native row count, preserving how physical wrapping of 4-cell representations can differ from cursor positions in native Vim itself. Ordinary Unicode still uses UnicodeWidth, with Snapshot and saved text intact.
- Split ASCII multicharacter control representations such as <xx> across the end of the line and omit combining characters after an overlong sequence from the display, following native Vim. For ordinary characters and combining sequences, core's decoded_grapheme projects only the value, preserving the original internal byte range for highlighting and indexing. Share Tab getvcol rules. Normal and forward Visual place the cursor at the end. Insert and backward Visual place it at the start. An existing forward Visual test expected position 2, but pinned native Vim showed col8. Kept the input and all cell-selection assertions and changed only the expected position to 7. Forward/backward/Insert were also confirmed in independent pty observations.
- The differential driver uses engine/Renderer after Loaded and actual rv-tui::draw and observes cells and screen cursor through vt100. Root dev dependencies use the same vt100 0.15 as existing TUI tests, adding only an edge to an existing package in Cargo.lock. Compare native text and edit positions. Color and the final status line are outside this gate, and the driver bypasses Root's file codec.
- Native showmode messages scrolled the text at 12 columns, so fixtures comparing the text area explicitly use noshowmode. The 2 Visual failures of the original 10,371 are retained in /tmp/rust-vim-overlong-view-mode-banner-failure.json. Native Vim was measured again with the same input without postprocessing expectations. The original 10,368 inputs and all native/Rust fields stayed intact. All 10,371, including the 3 Normal/Visual Tab cases, matched on every text cell, screen cursor, and edit cursor. Verify identical full and incremental redraw for all cases as well.
- Revisit when supporting nowrap, text-width changes from line numbers or split windows, large numbers of off-screen overlong controls, or additional combining sequences and encodings. This gate covers its stated fields, leaving Root decoding, search, all Unicode, color, and status for their own checks. The formal performance decision uses the absolute 100-sample gate. Comparison with a saved baseline whose Criterion version is unpinned does not establish a causal change.


## 2026-11-07: Preserving Overlong ASCII at Decode Time and Retrying Rejected BOM Candidates from the Original Input

- The symptom affected 128 inputs of the original 65,792, covering c0/c1 followed by 80–bf. Native Vim selected UTF-8, while Root fell back to CP932 or other encodings. Change Decoded::text to ByteText and accept only these complete 2byte sequences in the UTF-8 candidate. Ordinary UTF-8 follows the existing path after borrowed validation, while overlong sequences carry tagged raw bytes through Loaded. Overlong sequences of 3–6byte and surrogates remain outside this support.
- Overlong CR/LF are preserved without converting them into structural newlines. DOS normalization replaces only actual CRLF, and ByteText slicing and joining preserve provenance and the trailing bare CR. The buffer_text observation API specifically returns overlong ASCII values and in-line NUL. It is not used for bulk normalization before save or search.
- In pinned native observations, BOM FF becomes Latin1 “ï»¿ÿ” and BOM C0 x becomes EUC-JP `鏤神x`. Passing the input without the BOM to the next candidate after rejecting UTF-8 loses original bytes, so restart from the full input. BOM C0 is repaired to ? as a truncated UTF-8 suffix and produces a warning. Preserve the existing repair rules after a valid prefix too.
- A 3byte BOM by itself is an empty buffer with endofline=true in native Vim. Saving without edits writes only the BOM, while saving after input includes LF. Set the default in load_file. Loaded::is_empty_file identifies empty text while keeping meta.len=3. :read inserts no empty line. Keep this separate from endofline=false in pure decode stream round trips.
- All 65,792 original inputs matched with their order, native observations, and expected fields intact, so add the gate to CI. The 1,294 new cases use actual load_file→Editor notification and compare text, raw bytes, options, warnings, empty state, and re-encoding to pinned native actual save bytes. Verify real Rust saves separately through unit and pty tests. Keep the original 92pty cases and add 7.
- Revisit for overlong UTF-8 of 3byte or more, other BOMs or encodings, and search or capture re-encoding. ASCII start hints and stopping on overlong NUL are still pending in search. Decode success does not establish search or substitution completion.


## 2026-11-07: Separating Overlong ASCII Character Values and Consumed Ranges in the NFA

- Query the presence of raw bytes and overlong ASCII at specific positions without normalizing all Snapshot text. Context retains character values and original consumption ranges to evaluate dot/class/literal transitions. Evaluate overlong LF as core's in-line NUL value. Overlong NUL acts as a line terminator and advances to the next actual line. Native Vim can search past NUL for literal B. Preserve this by scanning original bytes for the start hint when no states are active. Ordinary strings and saved text stay uncanonicalized.
- Native Vim does not find overlong C180 with standalone @ but consumes it inside A@B. Use the nfa_get_regstart equivalent only to restrict leading-byte candidates, allowing candidate insertion while an earlier state is active. Preserve existing casefold regstart behavior and apply the new restriction only when raw bytes exist.
- Skip the proxy-reading prefilter for Snapshots with raw bytes. Preserve text_range's ByteText in nonlinear line Snapshots instead of reconstructing them from an ordinary String. Verify lookahead and backreference searches involving the same raw bytes. Ordinary UTF-8 retains the existing prefilter.
- scripts/differential-overlong-regex.py adds multiline/word-boundary cases and long-line chunk boundaries to the original 11,520 inputs. Compare matchstrpos and raw-byte captures, plus searchpos with z, which passes the specified column to the NFA. Ordinary search without z follows a separate search.c path that selects after matching from the start of the line. It requires its own evidence for Engine normal search. Retain the 128 differences observed without z. Explicitly reject numeric-character syntax per regex-coverage.md and exclude it from native match totals.
- Additional observations found that the literal path for A@B\c/AAB\c missed text containing overlong sequences. The case-insensitive literal fast path bypasses the NFA, so keep leading-byte candidate search and align only subsequent scalar comparisons with overlong ASCII values and original widths. Verify with 1,024 additional inputs and tests written first. Preserve existing native rules for the leading width.
- Revisit when implementing ordinary search candidate selection, canonical re-encoding of substitution captures, backreferences across raw/ordinary encodings, or overlong sequences of 3byte or more. Separately verify Engine's remaining proxy-based search start updates. This search engine result does not close M3, :s, or the file MVP.


## 2026-11-07: Substitution Capture Re-encoding and Escaping in an Intermediate String

- Native regexp.c vim_regsub_both escapes a capture when its first physical byte is CR/backslash. Otherwise it decodes with mb_ptr2char and re-encodes the value after case conversion. Overlong CR/backslash beginning with c0/c1 are therefore unescaped and reach the later CR split/backslash removal in ex_cmds.c. Keep raw-byte preservation in search Match.capture separate from this processing.
- State.append writes ordinary characters into an escaped intermediate string and re-encodes only captured, complete overlong ASCII values. Ordinary capture CR/newline/backslash retain existing case-control handling. An overlong sequence consumes case control as one scalar. finish removes escapes, turns CAR into a structural newline, and converts NL back to in-line NUL. An intermediate NUL produced by capturing overlong NUL terminates output.
- Tests written first verify [&] and undo/redo for all 128 sequences, plus case control and escaping. An additional escaping fixture initially mistook c1 bc for backslash, but it is vertical bar 124. 6 pinned native observations distinguished it from c1 9c. Kept the original 3 inputs as native vertical-bar cases and added 3 correct backslash inputs. Expected values follow the observations.
- The new differential comparison exercises actual Root load_file→Editor→:s→real :w! and compares saved bytes and cursor. Include all 128 sequences, combining characters, multiline cases, 10 substitutions, and undo/redo. Preserve complete native/Rust output. This extra gate compares the stated fields, while the original 963 full-state cases continue to cover registers and marks.
- Revisit for overlong UTF-8 of 3byte or more, incomplete capture boundaries, references crossing raw and canonical values, other encodings, or additional escaping across case controls. Keep the 10 unstable native cases from 44 original diagnostics open and close overall :s/file MVP only after their remaining conditions are met.


## 2026-11-07: Finishing :normal Through an Input Queue Completion Action

- Native ex_docmd.c ex_normal/exec_normal saves existing typeahead and returns to its caller when the specified keys run out. Add an internal action to the InputQueue segment, keeping reserved values out of ordinary keys. A prepended macro still runs before completion, so the action never interrupts the macro expanded by a final @a.
- NormalFrame stores the key sequence, original line-number range, caller input, and buffer. Move to line start only for an explicit range and keep the original repetition count even if deletions reduce line count. Close Insert, unfinished command lines, and pending operators. Leave completed Visual mode active as native Vim does. Group the entire range into one undo, and keep parent undo open for nested Normal. Physical Ctrl-C and Quit discard the frame.
- Preserve later typed keys until completion and yield every INPUT_QUANTUM. Retain the same queue during saves and resume after FileSaved. The public API rejects empty or out-of-bounds ranges, while clamping the next line after runtime deletion follows native behavior. Keep remap metadata and verify interaction with real mappings after map implementation.
- 1 of the first 1,200 differential cases lost NUL because the reference tool used nr2char(0). An independent native observation confirmed length 0. Deliver NUL with keymap.h K_SPECIAL/KS_ZERO/KE_FILLER (80 ff 58). Preserve the original NUL input and every expected field, correcting the key actually sent to native Vim. Retain the original mismatch and independent K_ZERO probe.
- Revisit when adding user settings for mapping/maxmapdepth, execution from global, deletion of another window/buffer, or reentry from Lua or Insert. Use native Vim's default recursion limit of 1,000 and existing Script/Macro input processing.

- When implicit Escape prepends counted Insert input, requeue the completion action to wait for replay. The test written first for %normal 3iX reproduced advancement too far down the buffer. Verify the fix, including undo/redo, with 9 unit tests and 48 additional full-state comparisons. Prepare empty-file fixtures as native 0byte files and retain the original discrepancy.

## 2026-11-07: Separating Global Line Flags from Execution Continuations

- Pinned native ex_cmds.c::ex_global/global_exe/global_exe_one first flags matching lines, then takes and clears each flag before executing Ex. Add a temporary set of lines to core Buffer, separate from named marks, and follow insertion/deletion/replacement through Transaction line changes. Native movement inserts and deletes the original lines, losing temporary flags. Drop unprocessed flags on Move sources and do not copy flags to Copy destinations. Named marks follow their separate Move rules. Deleting the last remaining line replaces it with an empty line, preserving any pending flag there. Undo does not store flags and operates only on flags currently present.
- engine GlobalStep starts Ex on each line. Queue the next GlobalStep first, so normal, macros, or I/O complete before the next line. Only the outermost global establishes an undo boundary, and internal normal and previous-context saving follow that outer boundary. Physical Ctrl-C/Quit and I/O failures clear flags and pending state. Stop the remaining lines on an Ex Result error, independently of displayed messages.
- Recursive global accepts only an all-lines range and tests just the current line then. :global! inverts the match, and :vglobal! is rejected with native E477. Allow omitted closing delimiters and bodies. The default body prints the current line. Pattern membership and position checks use existing Regex and raw-byte Snapshot data.
- Global follows native RE_BOTH and updates both search and substitution pattern slots. Separate the substitution pattern from replacement text and flags, so global alone does not imply a previous replacement exists. \& reuses the substitution pattern, while \/ and \? reuse the search pattern. A no-match :s during global moves on to the next line as native Vim does.
- Revisit for new counterexamples involving M4 buffer/window switches or deletion, Lua reentry, interactive substitution, mappings, large global performance, or interrupt responsiveness. Verify overall M3/M4/M5 and the final fresh-clone criteria separately.

- The 48 additional boundary cases showed that native line flags disappear on Move sources and the last flag remains on the empty line after deleting all lines. Rejected the original assumption that flags follow Move and matched observations and ml_delete/ml_append. When substitution sets global_need_beginline, apply the beginning-of-line adjustment at global completion after any subsequent normal.
- Explicit Escape from Script executes the Ex line, while implicit Escape generated at the end of normal input discards it. An independent :set ic observation distinguished them. Ctrl-R waits for a register name in an Ex line, without reusing the following Enter to execute Ex.
- If completed Visual mode remains active, the reference tool's observation colon automatically inserts a range, causing let to fail. Use Ctrl-U for observation in global comparisons only and have Root leave Visual mode equivalently at observation start. Preserve original inputs, all fields, and the original 840 cases, and independently record native mode V before observation. Existing callers retain default options.
- Visual lowercasing works on original bytes, with separate consumption and rewrite widths for swapchars/swapchar, without using substitution's intermediate escaped string. Preserve overlong ASCII forms. Keep the ASCII path that changes only the first byte and the UTF8 path that replaces the whole character independent. Verify with real saved bytes and cursor for the original 128 inputs and 72 ordinary Unicode full-state cases.


## 2026-11-07: Resumable Per-Line Execution for Substitution with Confirmation

- The 27 pinned native observations (/tmp/rust-vim-confirm-contract-native.json) verified y/n/a/q/l and undo/redo positions. Typed confirmation syncs undo on each committed line, while the remaining changes accepted with a form a single undo. After yyyy, undo affects only the last line. After a, it reverts all changes. Even within global, a Typed answer means undo reverts only the last line (see -confirm-continuations-native.json). Document this native interactive sync exception to the default single undo for global.
- Search the original line for subsequent matches on that line. Native Vim temporarily displays the accepted prefix with the remainder of the original line and delays final substitution commit until that line is complete. Applying ordinary substitutions one at a time to the real buffer would change lookaround, column constraints, and undo. When inserting a newline, insert prefix lines first and continue searching the remaining original line. After a multiline match, search the remaining suffix again as in existing synchronous substitution.
- Confirmation state owns the buffer, regex, replacement, line builder, match position, and Ex continuation. Build the display Buffer from a shared Snapshot and preserve the real buffer's undo. Only the view reads the display Buffer and highlights the current match. Answers bypass mappings and are consumed before global completion actions. End of Normal input implicitly escapes to finish confirmation.
- The 5 tests written first returned 101 in the corresponding -confirm-red.log because the new API was missing. Preserve synchronous substitution and make only the confirmation line builder resumable in a separate module. Keep the overall :s and replacement-text check open until confirmation, boundary, and full-state gates pass.

- Physical Ctrl-C sets got_int so u_savesub fails. Discard the uncommitted prefix of the current original line and save only an undo header without an edit entry. Keep committed lines and previously inserted prefixes. Distinguish this from committing a line on q/Escape in 12 independent full-state cases.
- A normal command after confirmation continues the current undo group. The Typed opening colon already synced undo, so execute_normal must avoid closing it again on entry. Reverify the original 1,288 Normal inputs. :&/:~ reuse the original replacement text and restore default flags when omitted. ~ uses the last search pattern. Update the Ex Parser's 30-minute verification after changing the pure parse closure.

- Defer previous-context mark finalization inside global and apply it once after the whole command. Finishing standalone/macro confirmation and global inner commands at the same point restores an earlier mark too soon, so use a shared helper to follow native outer normal_cmd boundaries. Reject force forms :&!/:~! with an E477 equivalent before preparing substitution.
- Completion verification passed 480 full-state cases, 944 Rust cases, 145 confirmation terminal saves, the existing 963 substitution/969 global/1,288 normal/126pty, and current release performance. Keep remaining overall :s work, 10 undefined native cases, other M3/M4/M5 work, and the final fresh-clone conditions separate.


## 2026-11-07: Connecting Mapping to Existing Queue Lookahead (In Progress)

- Keep the existing input queue, Typed/Mapped/Macro/Script sources, and remap flag. Look ahead through mode-specific tries, selecting a complete match or requesting a TimerId and waiting for the default timeoutlen. Distinguish longest match from literal fallback on mismatch, and stop lookahead at completion actions. Keeping the prefix in the same queue avoids duplicating recording, undo, and cancellation state.
- Record consumed Typed LHS 1 time at the existing boundary, sync undo, and prepend RHS as Mapped. noremap and normal! prevent further expansion. When RHS starts with LHS, native Vim suppresses remapping only for the first 1 character (getchar.c REMAP_SKIP), even for a longer LHS.
- Use Normal/Visual/Operator/Insert/Command mode sets. Generic map with ! covers Insert+Command, while mode-specific commands reject !. Bypass mapping resolution for register/mark/replace/g/text-object character 2, recording register names, and substitution confirmation answers, following native no_mapping.
- Native map.c looks up unmap by LHS, then by RHS only if absent. Check stage 1 success across the whole mode set, avoiding per-mode fallback. Preserve trailing whitespace in mapping RHS, including before a bar.
- Recording multiple keys in bulk on arrival or moving a prefix to a separate queue would duplicate macro start/stop, undo, and completion-action handling. Keep pending-prefix state, reject old TimerId values, and cancel generated input and the wait on Ctrl-C.
- Retain 28 native observations in /tmp/rust-vim-mapping-timer-contract.json. map! changes the Ex observation string, so capture full state in a timer callback. The first 14 cases matched all fields using the original method. case19 enters Ex mode with Q and exits 1 due to earlier E31, confirmed in main.c/getout and message.c/ex_exitval. Set expected exit code 1 only for that case. Retain the raw input and keep the observation behavior distinct from mapper discrepancies.
- The first implementation covers per-mode tries, replay, timeoutlen, noremap, and basic definition/removal of map commands. Extend special keys, modifiers, and interactions with recursion/macros/normal/global/save waits against native Vim. Reject unimplemented attributes explicitly and leave completion checks open until verified. Preserve dependency direction, library I/O boundaries, the absence of VimL expression evaluation, known differences, and existing corpora.

- For macro stop, preserve the starting offset of Typed LHS consumed before returning the first real key. Accumulate across Nop and another prefix wait. If stop q is that first real key, remove the corresponding raw keystrokes. A q after already returning RHS x or another key keeps the LHS. This follows native last_recorded_len. Retained the original 196 plus 6 additional full-state cases.
- The LHS limit is 50byte after native internal special-byte escaping, rather than 50 characters or 50 keys. Register simplified Ctrl/Meta aliases and unsimplified primary definitions separately and hide internal aliases in listings. Match native validation and side-effect order from simplified alias to primary, preserving the former when only the latter is too long. Keep unsimplified Control as Key::Control to avoid colliding with actual bytes such as Ctrl-X.
- Unsimplified modifiers preserve command meaning. Control digits are counts in Normal and characters in Insert, Command, and recording register arguments. Ctrl-Space moves forward by WORD in Normal/Visual/Operator, sharing the existing word walker's non-whitespace classification. Native dot recording omits modifiers, so only Ctrl-Space reverts to ordinary SpaceRight. Keep that separate from WORD repeat when W was typed.
- Ex timeoutlen/ttimeoutlen values and public Duration setters update the same value table and runtime fields. Apply type and minimum validation and reset, so :set changes behavior as well as display. Physical Ctrl-C retains its existing forced cancellation design.
- The native timer observer configures through normal! :setup. A direct execute_ex only on Root changes the initial check_pcmark boundary. Enable ex-driver setup_as_keys only for the new mapping gate, using the same :normal! path. Preserve existing driver defaults and comparison fields. For ESC+a pty comparison, explicitly set native terminal code set <M-a>=ESC a so it uses the specified Alt protocol. Retain the original bad observation and independent native evidence.
- At this point only basic global definitions are being verified. Explicitly reject <buffer>/<silent>/<nowait>/<unique>/<special>/<script>/<expr> and keep overall M3 :map work open. Reproduced the omission of short LHS prefix queries in independent native output and fixed it. Remaining attribute/local/query boundaries, unassigned Alt insertion, and additional save/I/O/macro interactions stay open for verification outside known differences.

## Mapping Attribute Execution Contracts (2026-11-08)

- Use per-BufferId tries for buffer-local mappings and retain the shared execution queue. Examine local/global candidates together and evaluate nowait in scope order, then native entry order. Distinguish the ordering of same-mode redefinition from splitting modes of a shared entry. Verified with 18+6 independent native observations, 367/442 full-state cases, and 31pty.
- Store silent in segment metadata and preserve logical input. Native cmd_silent affects displayed cells and cmdspos as well as strings, so pass the displayed cell values to View. command_line remains the sole logical text. A native timer callback interferes with cmd_silent, so verify UI by projecting callback-free pty output into vt100, separately from logical timer observations. Retain original observation failures and all 80 cells/cursor/ANSI.
- The script attribute stops ordinary key remapping and preserves & in listings. Keep VimL out of scope and reject expr explicitly. Script-local behavior and VimL expressions are not ordinary string execution.
- Unassigned ASCII Alt becomes a character with the high bit set in Insert/Command, and the raw macro register stores that character too. Confirmed in 2 independent macro observations using physical ESC+x and a terminal code setting, an ESC+a Insert observation, and an independent feedkeys observation yielding register iøQ<Esc>. 2 existing unit expectations that ignored Alt disagreed with native Vim. Retain the original text and failures in /tmp and correct the expectations without reducing input, fields, or assertions.
- Add an entry point to existing undo_changes for the missing :undo found in the additional corpus. Tests written first failed for ordinary and silent execution and passed with the same inputs after the fix. Numbered undo/force and earlier/later/undolist remain open. The command table change calls for another 30-minute pure Ex Parser fuzz run.
- Revisit for pinned native 8.2.3995 counterexamples. Persistence of the configuration Ex line, terminal cursor after silent redraw, ordinary options and overall M3, and M4/M5/final fresh clone remain open, without adding tolerances or marking them complete.

- For Alt observations, distinguish Vim's <M-BS> special key from delivering Backspace byte DEL using the designed ESC protocol. The latter's native terminal code is <M-Char-127>, which inserts and records ÿ. The original run setting <M-BS> failed to start with E518, and an independent probe specifying Meta with 255 also failed because the modifier remained. Diagnosed option.c/find_key_option and misc2.c/extract_modifiers and confirmed the correct byte in an independent physical probe explicitly specifying pre-modifier 127. Keep the independent M-BS ignored observation separate from DEL.

## Preserving Display Cells After Ex Completion (2026-11-08)

- 6 independent native traces confirmed that a successful or empty Ex line remains visible after completion and survives ordinary Escape, motion, and editing. Cancelling the command line or using Ctrl-L clears it. Silent input preserves the previously displayed cells, and only subsequent Typed characters overwrite the saved cmdspos.
- Retain existing command_line_echo cells after completion, keeping a single logical input string. Drop the cursor designation on completion and use the echo as View's fallback only when no message, Visual, or recording display is present. Starting silent input preserves display cells and resets only the input position. Message or mode display updates must not revive an old Ex line.
- Verify 3 new unit cases before and after the fix, and all 80 cells and cursor for the original 9 uncleared inputs and 9 previously cleared inputs. Extend formal CI to 18 inputs and 108 stages, keeping the original 9 inputs first. Keep existing status differences such as native undo counts and elapsed seconds, and the cursor difference after silent resize, as separate open observations with all comparison fields.

## Preserving vmap's Select Membership as Data (2026-11-08)

- Preserve native vmap's shared VISUAL+SELECTMODE data model without adding Select editing UI. Dropping Select changes entry lookup order, unique, and generic unmap's LHS precedence after xmap overwrites or removes only Visual. All 15 independent native predictions held, and 8 full-state counterexamples were saved. The source is map.c:304–312/715–777/863–899.
- Add Select membership to the registry. Execution still covers Normal/Visual/Operator/Insert/Command. Include Select in vmap/map mode sets, and handle only Visual for xmap. Apply the rule that an existing order is reused only when overwriting all memberships, including Select.
- Queries group modes for entries with the same order. Entries with different orders remain separate even when RHS matches. 6 independent native queries confirmed v/s/empty mode/! and distinct entries. Query order, sorting, and other unverified boundaries remain open. 4 new tests first reproduced runtime failures, and Ex37 passed after the fix. Revisit for native mode-mask or lookup-order counterexamples.

## Keeping History Local-Time Conversion in Root (2026-11-08)

- 9 native undolist screen observations showed relative seconds below 100 seconds, local hours/minutes/seconds from 100 seconds to under 12 hours, and local date plus hours/minutes/seconds at 12 hours or more. Keep OS timezone/DST out of core/engine by passing the captured now and header timestamps to Root in an Effect and returning formatted results in an Event.
- Root pins libc 0.2.191 already in the lockfile/cache as a direct dependency and confines localtime_r/strftime and tzset FFI to a small Root module. core/engine store only Unix seconds. Use the existing libc version without fetching another external crate. Check function results for NULL, length, and UTF8 and return errors.
- Revisit when adding non-Linux platforms, if native timezone/DST/display boundaries supply a counterexample, or after adding a locale change API in Root. Set TZ separately for each comparison child, leaving the test runner's global environment alone.

## Keeping the undolist Display Background Separate from History (2026-11-08)

- Even when a command after the listing's bar edits the buffer, native Vim overlays the list on a scrolled background of the text as it existed before display began. Keep the timing of real text edits and store only the shared Snapshot, cursor, and viewport from list start in a temporary HistoryBackground. Undo nodes need no Snapshot.
- View reads presentation_cursor/viewport across the same boundary as existing presentation_buffer. While listing, the screen does not follow the real cursor. Immediately after the list ends, a one-time restore request fits the current cursor at the bottom edge from the old viewport. Preserve M1's normal distant-jump rules and original tests.
- Revisit for native background/scrolling counterexamples, multiple windows, or continuations switching buffers during display. Old lines left by native partial redraw, residue at the right of a long command line, and interactions between :normal generated input and listing waits remain open in progress.

## Ex Continuation and Typed Responses During More (2026-11-08)

- Native More reads actual pagination answers through get_keystroke, preserving remaining mapping/macro/normal input. InputQueue extracts only Typed input, preserving the original order of generated prefixes/suffixes in mixed tapes and unexpanded repetitions. Avoid expanding large repetitions to search for answers.
- Resume commands after the bar exactly 1 time, with original input/silent attributes, after displaying the last output line. q/Escape/Ctrl-C/a new : cancel the unexecuted bar and restore the previous colon register. Interrupting undolist without a bar preserves the colon register. 4 independent native observations establish this distinction.
- Listing responses do not create undo boundaries. Apply normal Typed synchronization only after returning a regular key from the wait to the input queue. 2 independent native observations showed that after global deletes 2 lines with a More response, 1 u restores both.
- Revisit for native More/global/normal input-order, register, or undo counterexamples. Page recomputation and continuation on resize, native partial redraw, and related behavior remain separate open boundaries.

## Reading Configuration Lines and Unsupported Blocks in Root (2026-11-08)

- Configuration files use UTF-8 with optional leading BOM and LF or CRLF. Existing Ex APIs accept str, so report invalid UTF-8 with its line number and continue to later lines instead of executing replacement text. Only Root reads actual files. Treat NotFound as absence of optional configuration and report other I/O errors.
- Use a Command/Diagnostic enum to retain original line numbers and text whitespace. if/function are not evaluated. Within a function, ignore if imbalances outside the function boundary and track only nested functions. A function query does not start a definition. Pinned native ex_cmds.h/userfunc.c confirmed fu/endf/en abbreviations and the query distinction.
- Bars in known Ex commands follow existing parse_next. Only unsupported control sections need a structural scan excluding quotes, Boolean OR, and function query patterns. Retain 4 independent native observations that a bare mapping bar is a separator and \|/<Bar> is literal. Save the 2 incorrect fixture expectations separately and keep their inputs when correcting results and adding assertions.
- Revisit for native source structure, abbreviation, or separator counterexamples, additional configuration encodings, or changes to VimL support scope. This stage provides only the reader. main execution integration, diagnostics display, and asynchronous waits remain open.


## Executing Startup Configuration and Opening the Startup File (2026-11-08)

- Root Startup owns command sequencing. Add command_is_pending/command_needs_response and Ex execution from Script input to Engine. Keep pending internals private and distinguish completion from waiting for interaction. ContinueInput's scheduling flag can remain set after cancellation because the event is still queued, so exclude it when checking for actual work. Preserve ordinary input until configuration and diagnostic responses are complete, then process it. If cancelled saving leaves real I/O outstanding, wait for its completion.
- Diagnostics retain non-error Ex output neutrally as well. Message presence does not imply failure. Aggregate output only at completion or interaction, excluding temporary states such as “loading.” Use existing HistoryOutput and expose control characters with escape_default before wrapping. A normal startup without configuration gains no Enter wait.
- Native 8.2 main.c:create_windows avoids reloading a buffer already opened by configuration. Independent observation showed that configuration edit→normal x→write stayed on the configured file instead of moving to the startup argument. Subsequent Q and save operated on the configured file. Corrected the initial plan to always open the startup file after configuration, retaining old observations, pty expectations, and failures in /tmp.
- Native Vim retained Z when assigning the startup file after configuration normal iZ and saved successfully with ordinary wq. The first Root approach only assigned a name, causing an external-change rejection. Root now obtains metadata and passes it to Engine file state. Preserve normal external change detection and save processing. Native Vim also retains empty text after edit→undo, so detect use of the initial buffer through monotonic version rather than state_version.
- Revisit when implementing multiple startup files/windows, more startup options, or configuration languages. Current scope is the specified first startup file and Ex subset without VimL evaluation.


## ambiwidth Classification and Display State (2026-11-08)

- unicode-width 0.2.3 width_cjk excludes General_Category Letter/Modifier_Symbol, differing from pinned native Vim on Greek Ω/α and é. The first 128 full-state cases showed 12 execution mismatches, and a unit failure recorded width 1 for Ω. Use existing unicode-width for ordinary widths and generate the double additions from 179 pinned native mbyte.c:ambiguous intervals. Widen only affected characters with base width 1, avoiding overlapping additions for combining or existing 2-cell characters.
- Store width in per-Editor Ambiwidth/TextMetrics rather than process-global state. Index keys, CommandLineEcho/HistoryOutput, and confirmation scroll Effects carry width too. Prevent settings from leaking between concurrent Editor tests or into asynchronous work.
- Native screenpos() returned 0,0 when the start of a long wrapped line was off-screen. An independent screenstring/screen-position probe observed invalid screenpos and valid winline/wincol together. Keep the original 12 inputs and all cells and capture the cursor using the latter. Save the old screen JSON/script and failure separately.
- A stale top_screen_row when switching from double to single moves only Root's cursor to the top of the screen. Based on all native cells and a View test written first, clear the within-wrap skip and recalculate only on width changes. Preserve original expectations for ordinary jumps and resize.
- Sending literal Ctrl-V to native blockwise setup consumed it as command-line quoting, producing a Linewise register. Corrected it to Vim string notation \<C-v> and added the same Blockwise setup to Root ex-driver as existing clipboard-driver. Retain the original 128 inputs, expectations, and observations, and exclude invalid oracle results from match totals. Preserve the existing fallback treating types other than V as Charwise.
- Revisit when changing the pinned native width table, implementing per-terminal width adjustments or fillchars/listchars, or finding another native counterexample. Local nu/sw definitions and value ownership and M4 Window behavior remain separate.


## number/shiftwidth Ownership and First Load (2026-11-08)

- Implement ownership and inheritance for 2 representative options to make M3's declarative scope table and nu/sw syntax work in practice. Window splits, the jump list, and other local settings remain in M4. Declare number as Window and shiftwidth as Buffer without branching the shared Bool/Int/Str Ex logic. BelowMinimum Clamp/Default distinguishes the existing timeout correction to 0 from native sw restoration to 8.
- Native Vim restores the Window-local number value previously used for a Buffer when returning to it through the same Window. Give each Window a BufferId-to-value map and store Buffer values in Editor's BufferId-to-value map. Separate Windows have independent number values, and the same Buffer shares sw.
- Native setglobal sw=3 followed by manual edit B inherits Local3, while setglobal sw=3 in init followed by opening startup B keeps Local8. The first test incorrectly used startup open_file while expecting manual edit's 3. Preserve the full original test and verify manual edit and startup through their separate APIs. Switch inheritance through pending.edit only when reusing the initial buffer.
- A B created by :read with only a name inherits Global sw on its first edit. The initial proposal copied at name creation, yielding a saved full-state failure of Native Local8/Root4. Copy defaults at first load only if files has no loaded state.
- The unset quote mark on the same path was an existing defect also reproduced in an isolated build of preceding be97e67. Reload detection checked only for a known name. Add the file's loaded state to the condition. Preserve original failure and baseline build and keep core initialization separate from the undo/mark reload branch.
- Match native drawline.c and full-cell observations for number on a skipped row by turning blanks before the number into `-` when the line start is hidden. Recompute the numeric desired column for nu/ambiwidth following native option.c/optionstr.c P_RALL updates, preserving only MAXCOL. The evidence is 4 full-state mismatches immediately after changing settings and a test written first.
- Revisit for M4 Window creation/destruction and unloaded Buffer operations, setlocal/setglobal Ex entry points, and additional native counterexamples. Other local options remain open.


## External Shell Arguments and Terminal Handoff Foundation (2026-11-08)

- The filename expansion worker closes stdin and exits after 10 seconds, so interactive `:!` needs a separate runner. First verify argument construction and terminal-mode scope independently. Engine/main execution integration follows, and the M3 shell check remains open until then.
- Share existing shell tokenization, shcf splitting, and sxq/sxe quoting. Wrap external commands with shq then sxq. The construction-only API leaves stdio unset so the owner chooses inheritance or pipes. Filename expansion alone retains explicit null stdin.
- In case14 of actual native argv, raw sxe=0xff inserted no escape, while Root inserted ^. strings.c:vim_strchr avoids invalid UTF-8 matches. Preserve the old unit test's valid escape of 0xff using ÿ (valid UTF-8) and exclude only invalid bytes from the escape table. Retain the original failure/argv/input and added test failure. Verify all argv/cwd for 17 cases, the same 16 inputs plus 1 valid ÿ case.
- Save cooked attributes before the Terminal callback. Resuming raw mode without reverting a child's stty changes would make crossterm save the child's changes as the pre-start attributes, so restore saved attributes first. The RAII guard resumes even on panic. Return explicit resume failures to the caller and preserve both errors if processing and resumption both fail.
- If stdin is not a TTY, fall back to the same controlling terminal as crossterm. The original stdin-only API failed before the callback with /dev/null. Retain the original 8 successes and 1 failure. After the /dev/tty fix, all 9 paths matched even in pre-start termios. Use the existing Rustix version and add only the termios feature.
- Revisit when implementing exclusive handoff between the main input reader and child, interrupt/job control, ShellDone/Enter waits, or filters. Running user `:!` still requires execution integration.


## Ownership of the regular external shell and terminal reader (2026-11-08)

- Engine performs no side effects and passes a request ID, an owned command, and owned settings to RunShell. It pauses the edit queue until ShellDone and ignores notifications for old requests. Allow `:normal` to run the `:!` it generates, so the public command_is_pending flag alone cannot block execution.
- The interactive child inherits the real TTY, and Root excludes the background reader from polling or reading during that time. Only the parent temporarily ignores SIGINT/SIGQUIT, while the child restores their default behavior. The existing Terminal scope restores cooked attributes, and switching to raw mode for the input prompt must preserve the attributes saved by crossterm.
- Verify 6 regular physical input paths and 10 full states after completion. The contract for passing bytes prefetched by crossterm or queued in Engine back to the child remains undefined. Both Native and Root timed out while waiting for input in the batched payload observation, so the result does not establish a defect on either side alone. Preserve the original input and both traces, and isolate Native's typebuf/TTY boundary in follow-up work.
- Keep the `:!` check open until filename expansion, range filters, failure messages (Native's shell returned 7 versus Root's exit status: prefix), and comparisons of the full-screen prompt, resize, and special keys are implemented and verified. Revisit the design, for example with a PTY relay, if inheriting the real TTY cannot satisfy the agreed input contract.


## Exit diagnostics for external commands (2026-11-08)

- Rust's ExitStatus::Display differs from Native's message. Use Engine's pure shell_status_message for real terminal output as well, with explicit cases for numeric exit codes, signal termination, and Unix status 122.
- 122 is reserved by Native. Display Cannot execute shell even when exec succeeds and the process exits with 122. Keep the shell PathBuf from request time in pending state so an intervening set_option cannot change the diagnostic. Map a failed launch syscall to the same diagnostic with the shell name, keeping the underlying failure as an IoError.
- Verified with the original ANSI output and source for Native 8.2.3995 big, plus an additional exit122 run in a real pty. Strengthen comparison of the complete exit-code message and the signal/launch failure messages, and retain the existing input, saved bytes, termios, timeout, and assertions. Full-cell coverage of the prompt outside failure cases and filename expansion are still pending.


## Filename preprocessing in the external shell (2026-11-08)

- Keep Root's OS-dependent processing out of Engine and use the existing ModifyFilename and ResolvedFilename request IDs and continuations. Pass the resolved PathBuf without embedding it in an Ex string for reparsing. Port the algorithm for existing file operations' string modifiers to bytes, and keep the original entry point as a UTF-8 wrapper.
- Use OsString for the RunShell command and Editor's execution history. Keep execute_shell(&str) as a compatibility entry point and use execute_shell_os from Ex. Resolve the %/# Path from the actual buffer name without going through the register's display text. Compare the real child's argv and saved bytes for raw filenames against Native.
- Follow Native's expand_filename→ex_bang order by protecting ! in inserted names before expanding history. Leave spaces and similar characters unquoted unless explicitly requested with :S. Keep unknown modifiers and modifiers on <cword>/<cWORD> literal. Use 88 Native argv cases and 36 independent cursor boundary cases as the baseline.
- Implement the default filename characters and word classes, and compare the fallback for punctuation-only input and the boundary between Japanese and Latin letters. Keep the isfname/iskeyword options themselves, the argument list and special unnamed forms, re-expansion of names including the environment, additional modifiers and shell-family quoting, source/autocmd context, and filters open as separate work. Leave the known differences list unchanged for these items.


## Temporary-file execution for range filters (2026-11-08)

- Follow Native's default shelltemp path by redirecting input and output to regular files without adding custom pipe handling. Group the complete compound command in parentheses, then apply shq/sxq/sxe. Verified against Native's real argv and make_filter_cmd/append_redir in the source.
- Native inserts temporary names unquoted, so the runner creates a directory directly under /tmp on Linux with only a shell-safe prefix and random characters. Keep spaces or shell syntax from TMPDIR out of the unquoted script. Use the existing tempfile dependency. Compare quoting with Native again if the temporary location becomes configurable.
- Let the shell create the output file so a read error when the shell creates no file remains distinct from empty output. Keep any output produced on nonzero exit. Leave terminal and signal handling, input encoding and output decoding, and Engine's single undo and mark application to their respective owners.
- This change provides the default temporary-file input/output path. Regular :!, range filters, and :r !/:w ! remain open overall. Wiring shellredir/shelltemp, the pipe path, Engine/main integration, and the failure screen are follow-up work.


## Range filter requests, replacement, and synchronization of observations (2026-11-08)

- Distinguish regular RunShell from range-based RunFilter and share the existing pending_shell. Let the request own the snapshot, range, and FileOptions. Apply the response only once, after checking its ID and kind along with the buffer/window/version. Use Option<ByteText> to distinguish empty output from an empty line. Apply output from nonzero exits too, and preserve the text on I/O failure.
- Match Native's temporary-file read followed by deletion of the original range by separating Core's mark transformation from regular line replacement. Use one text Edit and record the undo line range in two stages. Verify that corresponding line marks survive, and check empty buffers, undo with identical text, and marks on original lines in global operations through independent tests and 30 full-state comparisons.
- The previous range rejection test was a temporary guard before integration. Keep its name and input, and strengthen it to verify the RunFilter request with a snapshot and range, as well as unchanged text, in line with Native's actual behavior. Preserve the previous version and preliminary runtime failure, and document why removing the rejection is intentional.
- Decode output with the existing fileencodings detection. Assert separately that input FF stays raw and that output is saved as UTF8 after being detected again as Latin1. Keep the new test's initial incorrect FF expectation and the independent Native evidence.
- Sending subsequent undo/redo while Native was running the filter produced different histories in 4 cases, so wait for the actual ShellFilterPost completion count in the new filter comparison only. Preserve the original key sequences, comparison fields, and 10-second deadline, and keep the old helper calls unchanged by making the optional argument default to None. Save the original failures and record the completion count in the observation JSON.
- Leave the default terminal case where a colon follows Escape by 160ms open separately from this implementation. Keep the original 5 inputs and expectations and record 4 passes and 1 failure. Fix the Native terminal input boundary before rerunning, with the wait and timeout settings intact. Keep it open as an implementation issue outside known differences and items awaiting human verification.


## Rechecking the Escape/Alt resolution boundary (2026-11-08)

- crossterm adds Alt to ESC+character in the same read buffer and returns a standalone ESC as KeyCode::Esc (confirmed in parse_event/UnixInternalEventSource in the version in use). When Root passes that result to TerminalKey, it can recombine it with a subsequent colon under a separate 1000ms deadline. crossterm's read boundary does not establish a logical resolution boundary. Converting everything to Event::Key broke the existing Alt mapping with 10ms spacing, so the experiment was discarded and the code restored.
- Engine's pending input API and 6 existing tests do not fully cover the real terminal. Reopen the single M1 check because the evidence for closing it was insufficient. Integration must place raw-byte reception, termcode parsing, and deadlines in one layer and compare Native's defaults and its explicit Alt protocol. Retain the design deadline requirements and defaults and keep the item open for implementation.
- Observed Native's default ESC+colon/x/a/CR independently across 12 conditions with simultaneous writes, 10ms spacing, and 160ms spacing. At 100ms, the 10ms cases were still in Insert mode with processing pending. Keep the original evidence. At the stable 1.2s observation, every case processed Escape and the following key separately. The 25ms branch in the source handles display ahead of time and provides no basis for a 25ms input resolution deadline.
- The earlier Native Alt comparison explicitly configured terminal codes, so it does not establish that default raw ESC+character inserts a high-bit character. The existing pty comparison for 47 mappings sends bytes 10ms apart and uses explicit ttimeoutlen=20 and Native Alt termcodes. The design must support both those inputs, expectations, and deadlines and the original 5 default filter cases with 160ms spacing. Keep logical Alt/macro representation and the existing pty-key expectation that Alt-x is ignored.
- In the experiment that resolved all inputs immediately, the performance runner also timed out at exit while waiting for an expected two frames. This is separate from missing a performance threshold, but the runner's own contract needs rechecking. Keep the original script, sample count, numeric thresholds, and terminal attribute assertions.


## Separate the termcode parser first (2026-11-08)

- Implement the pure InputDecoder in rv-tui as the first unit of T1. Do not use read boundaries as semantic resolution points. Keep I/O out of Engine and expose byte parsing and timeout boundaries through push/needs_timeout/expire/finish. Keep existing APIs and tests, leaving the OS reader, Timer Effect, Ex termcode settings, and replacement of the existing reader to follow-up work. Predictions and exclusions were recorded in advance in /tmp/rust-vim-termcode-plan.txt. The work instructions prohibit questions and external messages, so skip interactive and external refutation.
- Do not synthesize Alt from arbitrary ESC+character input. Use the actual getcharstr observation that default Native returns ESC and the character separately, and only the explicitly configured ESC+x code produces 248 (ø). Map byte sequences to KeyEvent and update the table explicitly with bind/unbind. Distinguish the prioritized full match from an incomplete prefix. When an incomplete prefix expires, reparse from the first ordinary key.
- ESC[H/ESC[F in the initial generic VT table were literal strings under pinned Native's default xterm-256color. ESC[1~/ESC[4~ were kHome/kEnd, distinct from Home/End. Keep all 40 inputs, remove the former from the default table, and preserve the latter in the existing crossterm KEYPAD state. Compare Native's raw internal key sequences directly. Limit the result to the observed TERM.
- Do not apply the termcode deadline to UTF-8 fragments. Preserve undecodable original bytes as InvalidByte(u8), and return any incomplete UTF-8 at end of input from finish. Root still needs to route those bytes to Buffer's raw byte input, preserving them through the edit path.
- Observe Native using getcharstr+str2list(c,1). The initial choice, keytrans, does not exist in this 8.2 release. Mark that first run with only an empty array as VOID, and preserve the original script and JSON. The corrected version asserts no Error detected, nonempty results, exit 0, and termios restoration. The driver translates to an independent internal key representation based on Vim's keymap.h and compares the original byte representation of each Native key.

- The initial BTreeMap candidate table sorted by bytes and preferred longer candidates, which additional Native evidence disproved. With <M-x>=ESCx/<M-y>=ESCxy, Native returns the shorter x first. With <M-x>=ESCxy/<M-y>=ESCx, when the longer x prefix expires, Native returns ESC and x separately instead of falling back to the shorter y. Use an ordered Vec and stop at the first full or partial match. The caller binds in priority order, such as Native's termcode name order, and rebinding the same bytes retains their position. Constructing that order from Ex/TERM is still pending.
- Preserve separately the initial new unit test body that expected longest match and the preliminary records for 412 source tests, 6 binaries, and 40 comparisons. Compare 4 additional inputs against Native for shorter-first, longer-first, and timeout behavior, keeping the original 40 in order. The original 40 passes do not cover overlapping candidates.


## Keep input termcode settings in Engine (2026-11-08)

- Record T1's scope, exclusions, and predictions in advance in /tmp/rust-vim-terminal-settings-plan.txt. Engine owns a BTreeMap from [u8;2] to Vec<u8> and uses no crossterm types. Unsigned name order is the basis for Native priority. Retain empty settings so Root can disable default codes. Truncate values at the first NUL as C strings. I/O and decoder integration are follow-up work.
- Native's key code options near option.c:2135 pass the right-hand side directly to add_termcode, unlike ordinary String options. +=/^=/-= all replace the value. Since the decoded word from set_words_indexed loses backslashes, process termcodes first from the original argument slice using the same start/end offsets. Preserve existing OptionDef processing and asynchronous option expansion.
- Read the two bytes of raw t_xx and <t_xx> at fixed positions so symbols are not mistaken for general set operators. Map basic special keys, F numbers, ASCII Meta/Control, and Char numbers to Native names. Reject an unmodified one-character find_special_key notation unless it names a known key. Native observations showed that <a> is invalid and <Char-97>/<M-a> are valid.
- The 84 p_term names in Native's optiondefs.h are ordinary terminal output options. Exclude them from this path to avoid storing unsupported output options as input codes. Queries, termcap reset, default TERM tables, and additional modifier forms remain open. Saving a new input code is the extent of executable support at this stage.
- In the Native comparison, run Ex setters, read stored bytes for 21 code names, and compare error presence and preservation of text and cursor. Since an unset code getter under -es can throw, wrap the getter in try/catch separately from command exceptions. The initial diagnostic probe exited with 1 because of that getter and is excluded from the official success count. Official runs require exit 0 from Native and the driver in every case. Query screens and full error wording require separate verification.


## Pass named settings and modifier patterns to the decoder (2026-11-08)

- Record T1's scope and predictions in advance in /tmp/rust-vim-named-input-plan.txt. Existing byte-sequence-based bind updates cannot reproduce priority when different Native names share an input sequence. set_named_codes takes the last setting per name and builds a table in unsigned name order, excluding empty values. Chain Engine::terminal_codes after the default iterator to apply overrides and removals. Keep buffered bytes, reparse them, and return any resulting events.
- Preserve unknown names in DecodedInput::Termcode{name,modifiers} without collapsing them early to generic crossterm keys. Final Native key normalization for aliases and modifiers and conversion to Engine Key remain follow-up work. Preserve the resolved KeyEvent behavior of existing bind/default and all 9 existing tests. Add only the new variant's observation branch to the old input-driver.
- Collect 136 values from pinned Native's full-screen getcompletion/getbufvar (output 84/input 52). ExpandSettings in the source excludes names with nonprinting bytes from completion, so those 52 alone are insufficient for the complete default input table. Values include ESC O*A and ESC[...;*X, so implement modifier patterns alongside named settings. Integration of the OS reader, complete TERM table, aliases, Engine deadlines, and cooked typeahead remains open.
- Native termcode_star recognizes a trailing *X as a pattern at length 3 or more, and permits omission of the semicolon in ;*X at length 5 or more. The @ in @;*X corresponds to 1 in modified input. Check full and partial literal matches first and stop at the first full or partial match in name order. Numeric decode_modifiers maps the low 4 bits of n-1 to Shift/Alt/Control/Meta. Also compared overflow and negative values against Native for Linux atoi compatibility.
- For a Native literal K+digit match, use a later code for the same sequence if present. Ordinary duplicate names retain the earlier name's priority. Compare the chain from Ex settings through Engine name order and the decoder to Native getcharstr using unknown aa/zz and direct mappings such as Meta. Full alias normalization for all default builtin keys remains outside verification.


## RawInput descriptor ownership (2026-11-08)

- Add Root-owned RawInput for OS input. Duplicate TTY stdin with CLOEXEC, or open /dev/tty when stdin is not a TTY. Preserve the original stdio. Only poll and perform one bounded read, distinguishing Timeout/EOF/Bytes. Callers own already-read bytes, decoding, deadlines, and decisions to stop reading. Include no internal BufReader or termios changes.
- A test reads the OS socket's unread queue from another descriptor to prove that the reader does not prefetch beyond the specified limit. In a real pty, use the same reader before and after a cooked child, and verify the child's stdio, input, and terminal attributes, CLOEXEC, return to raw mode after exit 0/7, and complete final termios restoration. Keep main's old reader at this stage.
- Simply directing Native's stdin to /dev/null causes the EOF fallback at ui.c:984 to duplicate the TTY onto stdin after the first raw-mode setup, preventing proper restoration of cached terminal attributes. Preserve that initial failure. In the comparison, use vim - from main.c:1982 to select the terminal first and explicitly redirect the child's shell with < /dev/null. This fixture aligns Root's fallback and the child's real stdio. The launch argv still differ.
- On Native's ordinary terminal shell path, the parent does not read input while the child runs. Distinguish bytes still in the unread queue from typeahead the editor already read. When integrating with existing Main, the party requesting the read must own those bytes, and the cooked callback and ACK must use the same owner. Keep M1 and :! open until this is addressed.


## Connect Main to a single raw reader (2026-11-08)

- The previous turn committed the RawInput foundation in 171e62db1bec6db36f68fb1e2d47aa2a0e44ee55. T1 predictions were recorded in advance in /tmp/rust-vim-main-input-plan.txt. Replace Main's reader here and share app::run between the regular binary and the explicitly configured pty driver. Follow the ban on questions and external messages, and prioritize the existing authorization to proceed autonomously over the skill's interactive review, external refutation, and confirmation of change counts.
- The 52 input names from getter completion omit nonprinting KS_EXTRA codes. Pass the 253 names in pinned Native's namespace directly to the getter to collect 15 codes. Use those 67 names for xterm defaults and exclude ordinary output capabilities. Other TERM values, unrepresented special keys and modifiers, and input outside the Unicode scalar range remain open.
- Root owns the code table, resolved output, and current deadline ID in InputState. Issue IDs through Engine's existing next_timer to avoid collisions with mappings and the original API. Ignore stale deadline IDs and keep UTF-8 fragments out of termcode waits. Read available continuation bytes before waiting and reserve the idle worker's 5ms for its own check. Preserve zero-deadline codes written simultaneously across read boundaries.
- The existing mapping fixture registered Alt terminal codes only in Native. Pass app::run an Editor with the same raw code set in Root via existing Editor::set_terminal_code. Preserve the 47 inputs, expected saved bytes, 10ms send interval, and 20ms deadline. Use the explicit configuration without adding test-only production CLI or environment settings or implicitly adding unconfigured Alt codes.
- Independently replaying the original pty-key iA/ESCxB/ESC/x/:wq in Native produced a single LF by default and Aø+LF with explicit Alt-x, differing from the old A+LF expectation. Preserve the original script and Native's original ANSI and saved bytes, then compare exact saved bytes for both protocols. Keep the distinction between default and explicit settings.
- In the new real terminal comparison for C3 28, Native inserted only Ã. vgetc at getchar.c:1872 collects the declared length before validation and also consumes an invalid continuation byte. Keep the pure InputDecoder's existing lossless contract and use the native_utf8 constructor for real input only. Also compare actual saved bytes for FF, split UTF-8, and overlong ASCII.
- The performance observer's old cleanup expected two Escape frames, one pending and one resolved. New Main emits just the resolved frame, and the original observer's 30-second timeout is preserved in the original log. Wait for the resolved frame before sending :q!, and keep exit 0 and full termios restoration checks. Preserve the 100MB, 100 samples for each of 10 conditions, numeric p99/maximum values, and gate aggregation.

- The formal regression run showed recursive macros starving Ctrl-C. With the background reader removed, always checking the receiver first prevents OS reads while ContinueInput stays queued. Root now alternates priority between raw input and notifications so sustained traffic on one side cannot starve the other. Add a failing unit test with a key and a continuation notification both ready before applying the fix. Keep other input-event boundaries, such as resize while busy, open separately.
- Independent Native observations also corrected the old pty-macro expectation that Alt-x is ignored. Keep all 8 key sequences and configure ESCx explicitly through existing Ex settings only for the Alt case. Native actually saved øøQQabcdef and reported Insert/Normal virtcol 3/2. Update the exact saved bytes and both cursor assertions. Keep the inputs and expectations for the other 7 cases and the 5 interruption cases that use them.


## Unnamed buffers and legacy modifiers for shell filenames (2026-11-08)

- The previous turn committed Main's raw input in fc2f99dbbaf027d5fb717c6bd5b3fa455e9f4b6e and completed rechecking the M1 input deadlines. Return to the remaining M3 filename work. Record T1 predictions and exclusions in advance in /tmp/rust-vim-shell-name-validity-plan.txt. Keep the overall goal and the ban on questions and external messages.
- Native eval_vars gives an existing unnamed buffer an empty name and considers it valid only when modify_fname consumes both :p and :h. Distinguish it from a nonexistent numbered or alternate buffer. Add Engine read APIs buffer_id_by_number/ex_filename_buffer, and have Ex request :p:h through the existing ModifyFilename with an empty PathBuf even without a name. Reuse Root's real cwd and trailing slash handling, keeping I/O out of Engine/Ex.
- Legacy %< and #< truncate from the last dot in the basename and include a leading dot, unlike regular :r. Do not consume :p or other modifiers after <. Modifiers after <cword>/<cWORD> remain literal. On Linux, consume :8 only once, either in the initial path modifier group or after the :h group.
- The first 225 comparisons found 18 differences. Native ran :edit from an empty initial buffer, while Root loaded a startup file directly, causing 14 initialization differences. Add an empty-name input to the driver so Root runs the same edit sequence from an actual empty initial buffer. When Native reuses the initial buffer for its first :edit, it sets that buffer as its own alternate, so align Engine's alternate name update on success. Leave startup open_file outside that update.
- The remaining 4 differences came from misinterpreting #<1 as legacy extension removal on the alternate name and passing it to the child. Explicitly return an error while oldfiles is unavailable, preventing execution under a different filename. Keep oldfiles, the argument list, additional modifiers, the environment, and source context open as implementation work outside the intentional known differences.
- Compare the complete argv, error presence, and original text for each of the 225 Native/Root inputs. In a real pty, compare :p:h/#1:p:h/parent from an unnamed buffer, :S with spaces and ! in cwd, and an invalid :p with no child launch, subsequent Q saved, and full terminal restoration. The first wait for Root's diagnostic timed out because it looked for a contiguous string in output containing per-character ANSI. Preserve the original script and log and correct the observer to wait for the same diagnostic after removing ANSI.


## Filename string substitution and resumed modifier processing (2026-11-08)

- Using the buffer Regex/Replacement directly on strings would give different meanings to LF/NUL, CR, tilde, and start/end of line. Keep the default buffer API and add compile_string and a Replacement string mode. Share the existing case conversion, captures, and original byte model. Preserve Native's distinction for overlong LF, which counts as LF in a character class but matches by original bytes for literal \n.
- Consolidate the duplicate Shell and regular filename modifier processing in Ex into a shared pipeline. If path modifiers follow substitution, return to existing ModifyFilename/ResolveFilename and reuse the sequence of resolved PathBuf values separately from the original command. Accumulate :p/:h validity for unnamed files across substitutions. Keep I/O and history updates out of Engine's pure substitution helper.
- Pinned Native's modify_fname does not skip a delimiter preceded by a backslash. It uses the first matching byte and leaves the suffix literal when the closing delimiter is missing. Explicit rejection of expression substitution follows the existing design. Non-ASCII delimiters, unsupported Regex, and filename environment handling remain open. Revisit when expanding observations of Native argv, regular edits, and PTY behavior.
- ex-driver's env::args panicked on invalid UTF8 argv in the new shell comparison. Use args_os in the verification driver as well and keep old inputs and expectations. In the new PTY edit, incremental rendering did not resend an existing e, so removing ANSI alone could not find the target. Preserve the original failure and use the existing vt100 projection driver to inspect screen cells. Keep the same input, expected bytes, and 10-second deadline.


## End guard for filename strings (2026-11-08)

- Native NFA_EOL checks whether decoded curc is NUL. A physical UTF8 end assertion cannot represent overlong C0 80, so use StringEnd only in string mode and accept either the snapshot end or the current position of an overlong NUL. Keep ordinary buffer $ behavior.
- During a linear search of a string with a guard, verify ASCII prefilter matches with WordNfa before returning them. The original string test containing LF detected a mismatch in the first fix, which bypassed the guard.
- Stop string search at an overlong NUL even if a real LF follows. Keep the virtual transition to the next line used in buffer processing out of string search. Only global substitution advancement follows Native's mb_ptr2len past the overlong character and starts the next search in the remaining string. Avoid unconditional NUL truncation or normalization of the entire snapshot.


## Filename substitution diagnostics and continuation (2026-11-08)

- Separate ParseErrorKind into Invalid/Unsupported/Limit while preserving existing display and source byte positions. The string recovery API converts only Invalid into the original value plus a diagnostic, and leaves unsupported syntax and resource limits such as depth as errors. Keep the old strict API. Native returned E872 for 129 captures and accepted 129 noncapturing groups. Reflect that distinction in the error classification test.
- The shared filename pipeline retains the last diagnostic. Filename IO recalculates from the original command and resolved PathBuf sequence without embedding expanded values back in Ex source. Keep the diagnostic in PendingShell so it survives display of the normal exit status on the cooked screen. Use the same approach for filters.
- Native's regular edit continues past a bar with a diagnostic, while read/write stop subsequent commands when non-silent. Use existing ExWarningPolicy. When stopping, keep the original colon register. For wq, exit after Enter following the write. On a diagnostic, discard generated input and stop global, while preserving Typed input. Compare macro/global full states, child launch counts, and real PTY save, confirmation, and termios behavior. The :silent! command modifier itself remains open.
- For non-ASCII delimiters, follow Native vim_strchr in searching for the character value of the first byte, leaving the suffix literal if absent. Unusual inputs where the actual split falls inside UTF8 require raw pattern/replacement/suffix. Report them as unsupported to avoid a panic or incorrect literal expansion. Keep this work open outside the intentional differences list.
- The old Ex fuzz candidate did not match the current lib.rs hash. Run a new 30-minute Ex run for the current version. Regex exposes parse_string and applies the original assertions to both modes. Audit by hash, distinguishing runtime code changed during the long run, including the Engine/Ex executor, from the unchanged pure parser call path. The fuzz run provides parser evidence only.


## 2026-11-08: Model shell read/write as filter I/O directions

- Based on Native 8.2.3995's do_filter/make_filter_cmd, 30 full states and stdio observations, and additional empty-buffer, single-line, history, and global observations, add Read/Write/Replace to RunFilter and keep the existing API as a Replace wrapper. Use only one side's tempfile in Root and keep OS calls out of Engine.
- For Read, keep the first address for undo and the last address for insertion separately. Represent Native's temporary address-0 cursor with cursor_before_start in the undo header, preserving existing saved_cursor and regular undo. The reason is the 0r undo/redo difference and Native counterexamples with multiple addresses.
- Write sends the range bytes to the child and preserves text, undo, and saved state without reusing save notifications. Handle ACK on the same real terminal reader and keep response keys out of the edit stream in headless comparisons. Revisit when connecting shelltemp/shellredir and additional codecs/UI.

- PTY showed that global Write in Native prompts once after 2 children, while Root prompted after each child. Defer Root's ACK until global ends, reusing existing Terminal's cooked scope and parent signal protection with a single input reader. Correct the erroneous 2 responses in the 75-state comparison to 1 based on the real PTY and add PTY assertions for 2 children before ACK and no second prompt.


## 2026-11-08: Own shell settings in the request and borrow the same terminal reader for pipes

- Based on Native observations of 24 settings, 66 states, and 28 byte cases, plus additional comparisons, pass owned ShellIoOptions in RunFilter. Retain the previous API as a default wrapper and pass Root a borrowed ShellIoConfig. Keep OS operations out of Engine and keep the worker from rereading mutable options.
- Initialize srr from the startup shell name independently of runtime set sh changes. Track explicit settings so they are retained. Base fish grouping on Native's raw shell name before argv unquoting.
- Every noshelltemp direction pipes child stdin/stdout and inherits stderr. Match Native input sending and output forwarding using Root's nonblocking poll and the same RawInput callback. The low-level API returns unconsumed bytes to the callback, and Main discards them to match pinned Native in non-GUI mode. The actual Native syscall trace sends only 1 byte to the child, waits for new ACK input, and does not return the remaining input to ordinary editing. Reuse in ui_inchar is conditional on FEAT_GUI. Read that echoes physical input also prompts for ACK on success. If the child exits early, use its partial output, and treat transient Interrupted as retryable.
- For pipes, skip fileencodings redetection, preserve internal original bytes and BOM, and remove the trailing CR. For tempfile encoding comparisons, explicitly configure Native with the design's utf-8,cp932,euc-jp,latin1. Keep this separate from the previous turn's vanilla Native byte observations and leave those records and success counts intact.
- Preserve Native's specific pipe Read/Replace paths for the undo cursor and operation-mark columns, and for change marks on empty Read. Add verification when connecting codecs, ++, prefetched input, and screens. Overall M3 remains open.

- A shell exec failure also produces status 122 and empty output for pipe reads and replacements. Convert only spawn errors reported by Root such as ENOENT/EACCES to that exit result. Keep pipe creation and fork resource failures as IoError. Pin the behavior with 9 actual Native full states covering undo/redo and both Root errno values across 3 modes.


## 2026-11-08: Separate temporary fileformat from persistent buffer settings

- Own FileIoOptions as Engine command execution settings without directly changing the saved state of existing FileOptions. Keep the default FileCommand/LoadFile APIs and add configured wrappers and LoadFileConfigured. Re-export FileFormat from Engine to avoid adding a Core production dependency to rv-ex.
- Native observations showed that write/read retain buffer ff and edit applies the specified value. Change only the byte request in SaveFile, and preserve PendingSave's buffer settings. Keep the original arguments with ++ in the filename continuation, and scope temporary settings to the command before the bar.
- Splitting Mac input on CR alone cannot reconstruct text containing LF. Swap structural CR/LF in ByteText that retains original bytes and reverse the transformation when saving. Preserve default decode/load behavior.
- The existing design preserves the presence or absence of a newline on the last line, so explicitly use nofixeol in Native differential tests, as in existing codec/euc-jp tests. All 10 differences in the 84 vanilla cases were limited to these saved bytes, and the original observations are retained. The 6 additional EOF cases verify Native default newline insertion, original byte preservation with nofixeol, and Root preservation. Record only design-driven differences as known differences, leaving unimplemented codecs and similar work open separately.


## 2026-11-08: Forced codecs and logical emptiness after conversion

- Give FileIoOptions ownership of Encoding and separate forced decoding from default automatic candidate selection. Re-export Core's neutral type from Engine to avoid adding an rv-ex production dependency. Remove BOM only for UTF8 and preserve original bytes in the same 2–6-byte forms as Native. Core character units and rendering for 3–6-byte forms remain required implementation work.
- Native's iconv replaces invalid bytes one at a time and omits incomplete suffixes at EOF. Keep the 30395 differences from the first 263168 comparisons and discard the model that replaces the entire suffix with ?. Also pin EUC-JP's differing prefix decisions for 8f A1 and 8f A2.
- Conversion can turn a physically nonempty file into 0 lines. Keep physical FileMeta length and pass Decoded's empty_buffer to Engine through the configured-state loader and new FileLoadedConfigured notification. Preserve the original Loaded/FileLoaded/load_file APIs. Shell tempfile processing also distinguishes 0 decoded lines from one empty line.
- Conversion-warning protection applies when overwriting the original file. A copy under a new name does not inherit it. Verify with 16 Native observations and actual saved-byte comparisons. Preserve the save backend's existing-file, external-change, and force conditions.
- Use test clock=1 on both sides for state comparisons. Native's readonly warning ordinarily discards input for 1002ms, which can be disabled using just the official test_settime(1). Only the new 388 comparisons changed, and the old corpus retains clock1000. Real terminal warning and delay remain separate work.


## 2026-11-08: Variable-length coordinates for original UTF8 units and non-scalar cells

- Keep the existing representation that preserves original bytes as proxy characters at the same code points, and extend the 2-byte-only boundary projection to source/logical ranges. Verify sequences of different lengths, combining marks, and reconstruction after undo/redo. Attach combining marks to literal C1 control characters too. Even the first fast C2 skip put end-of-long-line p99 at 18.634ms, so share a set of C1 positions between Buffer/Snapshot and add, remove, and move positions with Edit as for original byte positions. Avoid scanning the entire text on ordinary edits.
- Vim displays surrogates in hex and emits u32 values above the Unicode limit to the terminal as a single cell in Native UTF8. These cannot be represented as ordinary Rust char, so keep an optional leading value in the screen Cell and convert it back to bytes at the terminal boundary. Preserve saved data and registers regardless of replacement characters in Cell.text.
- For new motion comparisons, use Native feedkeys xt to match Engine's behavior of continuing to process physical keystrokes after a failed motion. Keep the original normal! version's 5440 cases and 169 differences and the existing 6920 normal! conditions and inputs. The new view converts Native's screenstring to a numeric u32 sequence to avoid JSON decode errors on invalid Unicode. Preserve the original script and results without substituting displayed values to force matches.


## 2026-11-08: Virtual end mark for blockwise put

- In case783 of the original 10000 fixed-seed cases, 2p on a width-3 block of `日x` followed by q on the next line differed only in ], with Native[4,7]/Root[4,5]. An independent build of 9cf5f99 reproduced it, confirming that it predates this UTF8 change. Native register.c includes omitted trailing padding in totlen, so keep the same planned byte count in the operation mark.
- Two of the old end values for the 7 existing unit inputs represented positions after a jump. Separately collect the raw mark, jump position, and mark stability after jumping for the 7 Native inputs. Keep the old inputs and positions for jump checks and add Native's raw mark and stability. This strengthens the Native contract while retaining expectations and inputs. All 192 additional full states and the original 10000 cases matched.


## 2026-11-08: Native exception for the C1 position property

- The existing proptest failed on U+0080 U+0C81. An independent 310d6cd checkout reproduced the saved seed, confirming an inconsistency in the expectation model predating this search change. In pinned Vim, 0l moves to col6 at the final X, confirming the prior implementation's treatment of C1 and the combining mark as a single unit.
- Keep all scalar and grapheme round trips, inputs, and assertions. Use UnicodeSegmentation with only C1 projected to ordinary characters of the same byte width as the expectation model, and verify scalar position, grapheme position, and flooring within a unit separately for the pinned counterexample.


## 2026-11-08: Unread input already sent to the pipe

- The existing read-one input test in the workspace lost B. A pinned test with the child sleeping for .08 also lost all of BC, confirming that successful delivery had been treated as successful consumption. Independently observed that FIONREAD on the Linux writer fd returns 2 unread bytes after the last reader closes.
- Keep the wait and the original BC expectation. Recover only the unread tail of the sent data and insert it before unsent typeahead. Also add a unit test that prevents waiting for stdin EOF after stdout closes first.


## 2026-11-08: Native UTF8 NFA values and original byte coordinates

- Keep original byte storage and expose the shared reader to ByteText/Snapshot to obtain 2–6-byte units, u32 values, and storage lengths. Separate literal checks from consumption in original coordinates, and preserve the public Thompson NFA path for ordinary scalars. Keep surrogates and out-of-range values distinct from FFFD in regular expressions.
- Follow pinned Vim cstrncmp/utf_strnicmp and compare case-insensitive backreferences involving raw values using the same original byte budget. Canonicalize capture output as Native regsub does, separately from ordinary edits that preserve original bytes. Visual swapchar rewrites only the first byte for ASCII, so keep its transformation separate.
- In the new buffer comparison, use cursor_start only for Native cursor() position normalization. Retain the 3 independent observations and original 40 differences, and keep direct find and the old 24192 inputs and comparisons. The numeric text observer is opt-in and compares non-scalars as u32 values when they would appear as invalid Unicode in JSON. Keep the old dump.
- Advance after empty filename matches according to pinned Native utfc_ptr2len. Account for original UTF8 length, combining tails, and default LAM-ALEF, and exclude incomplete original bytes from use as combining bases. Retain the existing rejection policy for 12 POSIX cases and unsupported syntax.


## 2026-11-08: Word-position conditions and match endings just before combining marks

- Align the 94 word-boundary differences for original bytes plus combining marks with pinned Vim reg_prev_class/utf_head_off checks for declared length and distance in physical bytes. Read only the previous bytes needed for the check and leave the snapshot unnormalized. If scanning an invalid sequence reaches its trailing continuation byte, use that byte's character class.
- The design statement that word boundaries cannot occur inside combining sequences conflated a zero-width whole match with a position condition. Native can start a consuming pattern such as \<.\+ at a combining mark, but cannot finalize the entire match just before the mark. Separate position conditions from MatchEdge based on all 38768 additional observations and correct the corresponding design statement.
- Original C08A is a word character when CompileOptions' KeywordSet includes value 10. Use the previous and current original values for word classification without reusing the noncanonical LF→NUL projection for character matching. Verified with 42608 cases including 3840 additional cases for an 8-character table. Keep Engine's iskeyword UI and ownership in M4, and exclude the 32 observations for the unimplemented set path from the Regex API evidence.
- Revisit if the pinned reference Vim changes or an independent counterexample arises for declared length, character class, or original bytes. Preserve the existing corpus, thresholds, intentional differences, and items awaiting human verification.


## 2026-11-08: Convert Native byte ranges to safe Edits

- After an invalid byte, pinned Native can leave the cursor inside UTF8, where x can delete just one byte. A prototype that only changed the forward character unit caused regressions, so separate character consumption, cursor normalization, and edit ranges.
- Keep Buffer.apply's UTF8 boundary requirement and use an explicit adapter to expand Native ranges to whole storage scalars. Restore fragments outside the range as original-byte ByteText and preserve the physical text bytes and inverse undo Edit. Avoid proxying the entire line or silently truncating the range.
- NativePos uses line and original byte column, while the existing Pos uses internal storage bytes. Verify concrete cursor integration in the follow-up Native head/step work. Revisit if a counterexample arises for saving partial bytes, undo, or marks, or if the local conversion cannot meet performance requirements.

- For Engine's Native cursor integration, use Native pointer logic only for step/head that touches invalid original bytes. Preserve the ordinary Unicode grapheme contract. For words, use direction-specific steps and the character class at the current position, allowing b to start inside a byte sequence. Distinguish Normal mode position correction from the uncorrected consumption endpoint of operator-pending l.
- In Insert mode, retain a validated Native cursor and save the starting position as an original byte column too. Keep storage position changes from expanding fragments into legal Edits from affecting additional characters, marks, or undo. Marks may use physical original byte positions, while Buffer.apply Edit ranges remain limited to UTF8 scalar boundaries.
- Restore history in Native normal.c's checkpcmark→mb_adjust_cursor order. For deletion redo on E0/FE/FF and append undo on FE/FF, determine whether the position is unchanged before head correction to preserve the previous-position mark. Reproduced in 288 full states and 36 E0 controls, establishing a behavioral difference independent of timing.

- Separate invalid original bytes from combining marks when projecting display boundaries. Represent a complete original UTF8 value as Some(value) and an invalid standalone byte as None. Only the latter creates a control-character-like boundary. Keep Native head correction separate from display grapheme partitioning because it depends on direction.
- A cursor retained by Native inside a grapheme group uses the screen position immediately after the group. Restricting this to positions inside UTF8 bytes misplaces a cursor at the start of the second combining mark. For ordinary Unicode, keep the existing correction to the start of the grapheme.
- For characterwise put, use Native head from the final physical byte of the resulting text for op_end, and move only the cursor left for a noncanonical NUL. Preserve original-byte registers and the partial-scalar Edit adapter. Add byte information missing from full states to opt-in register byte observations and keep the existing observation path at its False default.

## 2026-11-09: ++bad and decoding boundaries

- Put invalid-byte handling in FileIoOptions as Keep/Drop/Replace(u8), owned by the request. Keep it out of buffer settings and validate syntax only for write. Default None keeps the existing ? substitution. Observe Native's KEEP/DROP casing and single-byte ASCII syntax, rejecting Unicode replacements and empty values.
- Accept complete Native-format 2–6-byte units in automatic UTF8 candidates as well as forced UTF8. The existing c0/c1-only path incorrectly passed 3–6-byte forms to another codec. Preserve retry rules for incomplete tails and apply the bad setting only to accepted tails.
- The encoding_rs WHATWG encoder lacks targets for CP932's 1880 private-use characters, so add Native's F040–F9FC assignments. Keep the accepted decode range and dependencies. Compare Native decoding and saved bytes independently for all 1880.
- Keep Native readonly separate from the design's round-trip warning. Preserve overwrite protection as designed for valid CP932 that encodes to different bytes. Retain pre-encoding protection for the original file instead of producing Native's empty or partial target on conversion failure. For a non-forced save to the same name, check overwrite protection before encoding.
- Revisit on an independent counterexample in pinned 3995, loss of original bytes, original file, or undo, or a change in codec coverage. Keep binary, ++edit, additional codecs, and the real terminal readonly delay open as separate implementation items.

- Consume the ++opt token before quote/bar syntax and skip the character escaped by a backslash only when searching for the token boundary. Retain backslashes in the value. Validate the actual bad value in the execution layer. Check the shell ! after ++ options too, so bars in the shell body do not split Ex continuations.

## 2026-11-09: Metadata and initialization stages for read ++edit

- Implement ++edit before moving to ownership of the binary buffer setting. This sequences work within the same M3 file item, with binary, additional codecs, M4, and M5 remaining in scope.
- Keep FileOptions in the existing BufferFile and use a fallback map only for unnamed or unloaded buffers. Discard proposals to create a BufferFile with fake path/meta or overhaul the public API to move all file state. On success update only the current buffer's settings and preserve the original file's stat, recovery, and warnings.
- 24 Native observations disproved the initial assumption that all settings are unchanged on failure. Missing/permission errors retain format initialization, and directories fail before initialization. Send a request-tagged initialization notification from I/O so Engine can distinguish these without I/O. Exclude late replies through the request lifecycle.
- Native itself differs between Normal mode and -es in the empty line left by :r in an empty buffer. Two real PTY controls matched normal Root behavior, so keep editing logic and fix the added test's incorrect batch expectation. Add an assertion that both sides receive the same physical bytes for empty full-state inputs, and reverify all 388 without removing the 48 failures.
- Additional character-device boundary checks found 8 differences where the old loader reported success. Share Native's /dev/fd/ plus digits rule and reject disallowed character devices before read_to_end. Verify post-read error/metadata and saved bytes for 32 conditions including the original 24.
- Revisit if the Native pin changes, support expands to other OSes, or an independent counterexample arises for filename/stat/late response/EOF/BOM/save. Keep the known differences and items awaiting human verification unchanged.

### Ownership of binary and missing-newline state (2026-11-09)

- Keep persistent binary only in the existing buffer-local option, without duplicating the bool in FileOptions or BufferFile. The request distinguishes an explicit override from an inherited snapshot. Independently verified temporary write settings and persistent read settings with 1152 Native reads, 576 saves, and 192 tempfile/pipe cases.
- Represent empty fenc as Encoding::Internal and preserve the empty display name. The caller resolves the save format, so discard the proposal to duplicate force_format in WriteOptions. Use both binary and codec settings to decide whether to suppress BOM.
- Native fileio.c's b_no_eol_lnum is separate from &eol and does not follow ordinary edits and undo. The first 1152 comparisons had 120 saved-byte differences despite matching text and metadata, so keep the line number in Engine. Use 144 EOF cases to challenge read, undo, delete, range save, filter, and second write behavior. Reverify the design when adding save-failure boundary coverage or related tw/wm/et/ml settings.
- Preserve old inputs, assertions, known differences, items awaiting human verification, and numeric targets. Preserve the + concatenation error in Native setup and the real PTY save-and-exit timeout separately from corrected or diagnostic successes.

### DOS EOF Ctrl-Z line (2026-11-09)

Native fileio.c omits an incomplete EOF line consisting of a single Ctrl-Z in DOS and non-binary mode. Comparing Core character value 26 alone would also drop overlong UTF8 Ctrl-Z, so check only the literal in normalized ByteText storage. Determine newline state after excluding the trailing marker and keep endofline true for a marker-only empty buffer. Include incomplete A+Ctrl-Z, Ctrl-Z+LF, Unix/Mac, binary, and raw and overlong representations in the differential controls.

Add 3168 comparisons with the original 144 inputs first. The first 16 differences came from missing Native fencs setup, while text and saved bytes already matched. All cases matched after aligning the four design codecs. In the first full-state run, 10 differences occurred because setlocal nofixeol alone let the newly edited file inherit global fixeol=true. Preserve all original observations and add an assertion that both global and local are 0. Retain numeric targets, original inputs, and assertions.

### Aliases for the four existing codecs and BOM read state (2026-11-09)

Convert canonical aliases to the existing Encoding enum at Ex execution. On Linux Native, japan maps to EUC-JP. Do not accept unknown names by merely stripping a prefix. Preserve SJIS/MS932/windows-31j names and implement unavailable-codec fallback in follow-up work. Avoid copying the prototype's entire engine/shell or fileio implementation.

The 12 differences among 3636 shell alias cases and 14 among 228 independent cases showed that Native does not detect the BOM on subsequent reads when existing bomb is enabled. Reject reinserting the BOM after decoding because it also changes BOM-only logical emptiness and automatic codec detection. Pass pre-decode keep_bom as a request snapshot and redetect on new edit/++edit. Compare file read, shell read/filter, binary, and pipe independently. Revisit on a pinned Native counterexample, a change to buffer/request ownership, or a new codec.

### Shell-only Latin1 conversion and regular file protection (2026-11-09)

In 960 Native conditions, only Latin1 replaced unrepresentable characters with 0xBF. CP932/EUC-JP fail iconv conversion and do not start the child. Keep shared encode_output strict and have the shell input caller choose encode_shell_output. Reject simply mapping Unicode chars to 0xBF because overlong original UTF8 and incomplete suffixes behave differently. Reproduce Native's 8192-byte chunks, the remainder left after the validation pass, and in-place Latin1 conversion in a working buffer.

Confirmed that all inputs, child activity, text, metadata, and error presence match between the original 960 Native cases and the new 960 prepared with actual Ex. Retain the original 4 markers and add them to regression coverage. Verify strict regular file saves separately. Revisit if pinned Native changes, another codec or OS is added, or an independent chunk-boundary, range, or trailing-newline counterexample appears.

### Named Japanese encodings and prefix ownership (2026-11-09)

Use 400 Native cases and all 197376 single- and double-byte cases to distinguish SJIS JIS Roman and standard JIS0208 from MS932/Windows31j CP932 mappings. Map SJIS row and column coordinates to standard EUC-JP to avoid duplicating the JIS0208 conversion table. Preserve the initial column-offset and EB–EF EOF misclassification observations and fix them against all Native units.

11 additional Native cases confirmed that SJIS canonicalizes prefixes, while MS932/Windows31j retain prefixed names. Reject the initial plan for unit variants only and give the 2 noncanonical variants an EncodingPrefix so their names and conversions belong to the same request snapshot. Avoid duplicating ownership in a separate buffer-name map. When the type change is confirmed necessary, verify the PID of the previous Regex fuzz run, stop it, and start a 30-minute run with the new type. Do not count the interrupted run as a success.

Encoding the 10244-character set found 33 Native one-way alias differences. Add 5 aliases to the shared CP932 encoder and 3 to SJIS. Keep the original 71708 cases for 7 codecs and compare 81952 including plain CP932. Distinguish errors in checking Native's error filename prefix from actual byte differences, and accept only E513 as the expected error. Revisit for a pinned Vim change, another OS, a counterexample for added names or prefixes, or differences in original bytes, EOF, save, or undo.

### Ownership of arbitrary encoding names and converter boundary (2026-11-09)

30 Native missing-file cases confirmed that a new buffer retains an arbitrary-length canonical fileencoding name even when unavailable. Use Encoding::Named(Arc<str>) and Clone FileOptions/FileIoOptions for ownership in requests, buffers, and snapshots. Avoid an unnamed Unavailable unit variant, fixed-length strings, global interning, and alias maps because they lose names, impose limits, or duplicate ownership. Open converters in Root so Core/Engine/Ex stay free of I/O.

An additional 400 Native cases showed UTF16LE/KOI8-R were available, so try unknown names. Manage Linux libc iconv with RAII and fall back to existing Internal/UTF8 only if opening the conversion fails. Unlike iconv, Unicode builtins have a BE default and their own BOM and surrogate/UCS value behavior, so use dedicated Root conversion. Place the 60 canonical names and 61 aliases in Ex using data preprocessed from mbyte.c for Linux, and compare 751 spellings with Native missing-file fenc. Preserve default automatic ordering of 4 codecs and existing conversion of 7 codecs.

A prototype briefly matched Native 0xBF output for ordinary Latin1 files, but was reverted because the design prohibits overwriting with unrepresentable characters even with :w! and explicitly rejects this in existing known differences. Keep 2-pass in-place substitution for the shell only. When mapping complete Native UTF8 values to Latin1, reject unrepresentable non-scalars before the proxy's 3 bytes can pass through. Preserve all new observations of incomplete original-byte sequences, UCS2 truncation, and target destruction after Native's validation pass, and assess them against the design's protections. Keep mismatches visible and reserve known differences for their documented criteria.

Revisit for a change in pinned Vim, OS, locale, or iconv availability, or counterexamples involving incomplete UTF8, Unicode boundaries, stateful codecs, or shell force. 128 full states, 112 new PTY cases, existing regressions, and formal gates for 1401 Rust tests, all builds, and performance passed. Keep the initial wait-for-exit failure in the old alias PTY group. The second full-group run and 16 controls with identical input passed. The wait function race was reproduced independently without establishing the cause of the initial real PTY failure.

### Save comparison expectations and existing protections (2026-11-09)

The initial oracle required literal Native byte parity in the 528 additional save cases, contradicting existing protections shared by all codecs: reject unrepresentable characters even with :w!, preserve the target until conversion succeeds for atomic saves, and map Latin1 one byte at a time. Assert these existing protections in the 8 Native UCS2 truncation cases and the 12 cases of UTF7/ISO2022/KOI8 target destruction after E513. Latin1 retains its strict rejection of Japanese text, emoji, and non-scalars. For 2 incomplete Latin1 sequences, Native's in-place writer changes the initial ASCII in the text and writes a NUL absent from the input. Save the original sequences as designed by mapping individual ByteText bytes to their corresponding single bytes. These cases exercise existing protections and stay in coverage.

Keep the original 528 Native cases and previous failure JSON, and first assert actual Native bytes and errors. Independently determine ordinary parity, rejection of unrepresentable values, atomic protection on E513, and preservation of individual original bytes from the target value, codec, and original bytes. Compare all text, metadata, and physical files. Investigate unexplained mismatches separately. Verify the 24 Latin1 cases in the original 480 with the same strict rejection. The temporary BF policy for ordinary files has been reverted.

### PTY wait conditions and exit observation (2026-11-09)

`wait(predicate)` uses process exit itself as a condition. A child can exit just after the predicate returns false, so recheck the predicate when the liveness check observes exit. If the condition remains unmet, fail as before and keep the 10-second deadline and the saved-byte, original-file, and termios checks. The caller still judges exit-code success and wait accepts exit code 0 or nonzero as completion.

Read 26 actual wait functions from the syntax tree and deterministically verify the race when observing exit codes 0/7, exit without meeting the condition, deadline expiry, pump, and already-met conditions. This does not establish the cause of the earlier transient real PTY failure. Implementation data is unchanged, and the corpus and assertions outside the 23 changed functions are preserved. Revisit if the wait predicate has side effects, clock or input ownership changes, or a new counterexample requires unread output after child exit.

### Physical readonly warning input and correction of the earlier hypothesis (2026-11-09)

The earlier claim that Native's readonly warning normally discards input for 1002ms was unsupported by the 4 physical input conditions tested here. Send x to each 0644/0444 file, then iX 150ms later, then Escape and save under a different name after more than 1 second. Both Native and Root saved Xbc. Only readonly Native showed W10 and waited with ISIG=true, both absent in Root. Keep the earlier observations and avoid adopting a general unread-input discard rule or extending the current findings to all input types or interruptions.

Treat Native readonly and the existing round-trip warning as separate states. Observe permission-based readonly on load and pass it to the requested buffer after a successful load, using the request ID. Observe Native's boundaries before implementing the first-change warning, a repeated warning after undo, silent, SIGINT, and resuming generated and physical input. Keep sleep and terminal I/O out of Engine, and separate Root's temporary terminal state from the waiting effect. This undo verification leaves runtime unchanged and the file MVP and overall :! work open.

### Own readonly in the load result (2026-11-09)

Add a neutral Loaded.readonly bool to the existing successful load result instead of adding a separate permissions notification and pending flag. This preserves the existing FileLoaded/FileLoadedConfigured/load API notification forms and applies failure, stale request, and additional read checks to a single result. Existing hand-written Loaded values only need a source migration to explicitly set false, with inputs and assertions intact. Keep POSIX mode and I/O out of FileMeta and check write bits and access(W_OK) in Root. Engine's readonly/ro is Buffer scoped, and the global option uses existing OptionTarget processing. Successful edit/reload updates only local readonly from actual permissions, and read/read ++edit preserve it.

For a regular save to the current name, return Native E45 before checking partial-save restrictions. The current buffer's readonly does not block a copy. On notification that a forced save to the current file started, clear local readonly, leaving it intact for stale requests and copies to other files. If an older caller returns FileSaved without a start notification, clear it on success as well. Preserve the round-trip warning and pre-save protection on conversion failure. Implement W10 display, Native's 1002ms and SIGINT behavior, and input resumption in the next integration step. Permission ownership verification covers only the current step.

Even after clearing readonly as a logical option, Root separately checks real file write permission before save. Checking for any mode write bit cannot classify 0464, which gives write permission to the group only. Use the same POSIX mode and access(W_OK) for load and save/start notifications, and retain the explicit force override. The new unit test keeps 0644/0444/0464/0644 and uses a nondestructive write-open as its independent oracle. Root and ordinary UIDs differ for 0464, so avoid expecting UID-independent true. Record the result as verification under the current execution identity, with no claim of running as root.

### Normal dispatch boundary and independent prototype before W10

Extract execution of a parsed Command to execute_normal_command in input.rs. Reinjecting original keys after warning can reinterpret the count, register, or input source, so resume from an owned Command and QueuedKey/silent before begin_change. Keep behavior unchanged in the extraction and verify with all existing tests and differential comparisons.

In 77 Native batch observations with the cursor fixed by gg0, g- without history warns and g+ does not. setlocal ro on a clean buffer resets the warned flag even when already true, whereas setglobal ro preserves it. Silent execution still updates warningmsg and the warned flag. Connect the warning to Native's undo-save and edit-start boundaries instead of issuing it uniformly by command name. Batch evidence is limited to behavior outside real terminal wait time and interrupts.

To preserve Main source and binary during the formal differential run, isolate the prototype in /tmp/rust-vim-w10-work with a dedicated target. The current 9 Engine and 12 Main PTY passes cover only the basic Normal mode path. Preserve the temporary tree's uncommitted diff and record its location in progress while Ex substitution, other unconnected paths, and the full gates remain open.

### Basic Normal mode W10 paths and signal ownership

Normal mode x, Insert start, u, Ctrl-R, and g- stop before begin_change, saving parsed Command, QueuedKey/silent, buffer, and request together. Ignore stale notifications and cancel remaining normal/map input on interrupt. Changed buffers, yank, and x in an empty buffer skip the wait. Silent execution consumes only the warned state. Reset it on buffer-local readonly=true, even if already true, and on reload, while global-only settings preserve it. These boundaries follow 77 Native batch observations and preliminary failing tests.

Manage the warning's display lifetime separately from the cursor. Native retains W10 after yy or Ctrl-C and returns the cursor to the text after waiting. Engine identifies the completed warning and View keeps the cursor in the text when displaying the footer. Invalidate the render cache after Main's temporary rendering. Keep the initial footer difference, the subsequent cursor difference, and the preliminary failing tests as failures.

Root waits 1002ms without reading ordinary input and owns only temporary SIGINT/SIGQUIT handlers and ISIG. In Native os_unix.c:mch_delay/deathtrap and real PTY observations, Ctrl-\ ends the wait while allowing the edit to proceed. Treat only SIGINT as an interrupt and use a separate wake flag for SIGQUIT completion. Publish the worker handler's interrupt value through the wake flag with Release/Acquire. Add no external dependencies.

In the latest prototype's first workspace run, the unchanged filename_paths quoted expansion test failed once. The same 25 tests passed in both original Main and the prototype, as did a subsequent full workspace run. The initial cause remains undetermined. Keep the fixture and assertions and retain the initial log. The basic Normal mode passes leave full W10 editing, file MVP/M3, real I/O fuzzing, and fresh-clone release verification open.


### W10 substitution save boundaries and display state

- Route the first readonly warning in ordinary substitution through the existing confirmation row task. Recompiling Regex/Replacement or rerunning raw Ex could update substitution-history ~ expansion or pcmark twice, so own and resume the actual Prefix/Row save stage. Keep the existing bulk path for ordinary substitution on already warned, modified, or writable buffers.
- Actual SIGINT in Native 8.2.3995 has operation-specific effects. x leaves a register and empty undo header, o/O leave an empty line, and u_inssub saving 0 target lines leaves a newline prefix. Confirmation y is only a preview until actual save. Distinguish these cases in differential tests with original inputs and correct old expectations that differ from Native using an independent real PTY oracle.
- Own the ACK background's text, cursor, viewport, highlight, and outer global command together. Keep display-only coordinates separate from the actual text position. Cover post-warning reporting with default report=2. Print, variable report, long output, and resize remain open in W10. Revisit when implementing these paths if Native message line counts or retention rules expand.

- An independent PTY confirmed different starting positions between Native -c setup and keystrokes after startup. Preserve ex-driver's default entry point. Set startup_cursor=true only for new full-state W10 actual SIGINT comparisons to use Main's startup conditions. Preserve the initial positions, inputs, and expectations for old mapping/global cases.


### W10 interruption of Normal mode undo/redo

- Native u_do completes its count loop even if got_int is set after warning, so for Normal mode u/Ctrl-R only, execute the retained Command on interruption and then discard the remaining input. Keep the existing history replay and count. Pin 60 full states covering empty history, 1/3 saved changes, oldest/intermediate positions, and counts 1/2/9, and compare saved bytes.
- History display remains open. Native's Normal mode footer switches to history information while Root currently retains W10. g-/g+ and Ex undo/history have different interrupt stop rules based on move direction and target search. Implement them from separate failing golden tests. Revisit with a new Native counterexample involving multiple headers, branches, time, or save boundaries.


### Ownership of history information and Ex ACK display

- Base undo report counts on line-save entries from Native u_savecommon/u_undoredo. Core provides only single-line reuse among the latest 10 entries and neutral post-replay line counts and header information. Engine owns English reports, relative seconds, and date/time format requests. Delegate local-time conversion for older dates to Root's existing formatter and keep clock and locale I/O out of Engine.
- Consecutive Ex undo commands have multiline reports and ACK, while consecutive normal! or typed undo retains the last report. When a readonly warning precedes normal!, retain ACK afterward too. Capture the buffer/cursor/viewport before the first report as background, then return to current text after ACK. Follow Native's actual CTTY composition observations.
- For :undo {number}, use 0 as the origin and require an exact match for positive numbers, reporting E830 when absent. Keep this distinct from earlier/later nearest-target search. For a specified number, prioritize the after header according to Native u_undo_end absolute rules. If the target is absent and a bar follows, cancel subsequent commands and preserve the previous colon register.
- The real terminal comparison for this change uses 80x24. Wrapping, paging, and resize for long readonly output and arbitrary mixed Ex output remain unverified. Revisit with additional Native screen counterexamples for these cases.


### W10 save boundaries and redo for Normal mode edits

- Range operators record registers and operation marks before warning, retain the resolved range, and resume without recording the register a second time. Ex line APIs retain a separate context, keeping unconnected Ex warnings out of Normal mode waiting. r warns only after validating the count, and d$ on an empty line needs no save. Keep the header without entries left by failed Native u_save.
- Handle interrupted Put by register type and save point. Apply linewise Put to a nonempty buffer. Characterwise and blockwise Put and Put into an empty buffer stop at the second positive-size save. Leave the special . path and full blockwise coverage outside the new 184 cases, with their own follow-up comparison.
- Keep interrupted dd/dw/J/~/gu/gU in redo, while r preserves the previous redo. Repeating an unfinished Change with dot waits for new Insert input, so distinguish an empty completed Insert from an unfinished one with a flag. For J, record the adjusted valid count from Native nv_join in redo and resume the original Command after warning with its pre-adjustment count.
- Root prefetches only raw typeahead already available before warning, discards it on SIGINT, and retains it on SIGQUIT. Pause reads during the wait, then feed one byte at a time so later :set changes can alter decoding rules. This follows the independent FIONREAD probe (Native 0/Main 2), the SIGQUIT save difference, and matching saves and zero counts after correction. Keep terminal NOFLSH unchanged.
- Show both typed i/a showmode and W10, and match the Native screen's footer lifetime across line-count changes, Insert input, and exit. The comparison covers 72 selected 80x24 pairs. Long output, resize, other Ex/read/filter paths, and W10 overall remain open. Revisit with new Native counterexamples from unverified paths.


### W10 for Ex line edits and unreported moves

- Ex delete stops after recording the register and before line save like Normal mode, but uses a dedicated Ex intent to preserve dot. Own the resolved range, register, and remaining Ex commands, and resume without yanking again or resolving addresses again. If interruption cancels commands after the bar, restore the previous colon register. Yank and moves that do not actually change position do not consume a warning.
- Native do_move/ex_copy copy after a 0-line save at the destination. On SIGINT, copy completes. Move alone fails at the positive-size save of the source lines and retains the copied text and moved marks. Keep the ordinary move Transaction and use Core MoveInsert only for the interrupted path to record copy entries and mark movement.
- Interrupted move text participates in undo/redo, with modified=false. Reverting state_version to its old value cannot distinguish the undo target after save, so reject it based on 4 new Native observations and preliminary tests. Compare Node unreported_state as an unreported saved state and clear it on successful save. Even with an empty header, the undo target after save becomes modified despite identical text. Invalidate clean judgments for history outside the saved position, as in Native u_unchanged/u_unch_branch. An empty reservation before a save inherits the previous unreported state.
- Native interrupted move never reaches changed_lines and does not redraw the copied text immediately. Separate display background from text, save state, and actual cursor. Cursor movement alone keeps old lines and ~, and Ctrl-L or a text change clears the background. For display indexing, measure only cursor lines absent from the old display buffer in the actual buffer. This follows a preliminary View failure and 10 independent Native screens. The selected screens leave combinations of long lines, scroll, and display option changes unverified.
- Display p/l/# flags after the wait. Route warning and print output through the existing readonly background and ACK. On interrupted copy, stop text output and retain only the line-number prefix. On interrupted move, stop before print. Keep the 9 differences in 12 selected print probes, the new View's preliminary failure, and the original state, save, and ISIG conditions.


### W10 for read/filter and unnamed buffers

- Warn before saving undo for an ordinary file read. Own path/after/FileIoOptions and subsequent Ex commands, and defer subsequent commands until Load completes after resumption. Interruption leaves only a 0-line undo reservation and skips reading text. Shell read/filter own a prepared RunFilter request and apply output even on SIGINT. Replace with a reserved 0-line entry joins the same undo via Continue. This follows Native ex_read/do_filter/u_save order and the initial differences in all 16 cases.
- An explicitly named existing buffer becomes alternate even after interruption, while a new name is not created. An argumentless read retains the existing alternate. Fix the 12 differences among the initial 20 cases and confirm parity in all 20 full states. Keep filename modifier diagnostics through the wait, finish the current read on resumption, and stop subsequent bar commands. Carry the colon register from before asynchronous path resolution through warning and Load. Main display and ACK for diagnostics remain separate work beyond state parity.
- Default filter reports for more than 3 lines retain the pre-warning background and an ACK with counts. Fewer lines retain the W10 footer. A global file read clears W10 on normal completion and reports filename, line and byte counts. On interruption, it retains the command, W10, and Interrupted. Evidence comes from selected real terminal pairs at 80×24, with combinations of codec displays, long output, and variable report outside coverage.
- Connect enew/ene to existing buffer management to set up unnamed reads. Reject dirty buffers without force, keep the named alternate when repeatedly opening an empty unnamed buffer, and default local readonly to false for new buffers regardless of global readonly. Fix based on 7 differences in the initial 24 cases and a new unit failure, and verify with 36 states including switching back to the alternate. Overall M4 buffer/window management remains open.
- Keep W10 ordering around tempfile input encoding and setup failures, diagnostic Main rendering/ACK, long output, and resize open as unverified or divergent. For existing tests, change only the protocol to send a warning-completion Event, preserving all original readonly and text assertions, differential inputs, and thresholds.


### Display and waiting for reads with filename diagnostics

- Preserve existing error strings. Give Regex Parse an optional Native message and FilenameDiagnostic message/display fields. Determine E53/E54 from capturing versus noncapturing and whether the original opening token was escaped, without guessing Vim error numbers from Japanese message text. Keep the original Display and unmatched errors. Use 4 independent Native observations and existing assertions pinned to Japanese messages.
- For a read with diagnostics, own the diagnostic and completion phase in a dedicated display state and connect it to the existing readonly background and ACK. Normal completion clears W10 and displays filename, line and byte counts. Interruption retains the diagnostic, W10, and Interrupt. Release ownership on ACK or switching to a different buffer. Verify using 2 preliminary View failures and 1 stale-switch failure, followed by passes in the same tests.
- Native regular read took about 1.016 seconds, versus about 2.009 seconds normally with a diagnostic, 1.158 seconds on QUIT, and 0.164 seconds on INT. Add the 1006ms from filemess→check_for_delay to Root's existing WarnReadonly wait. A first SIGQUIT ends the 1002ms wait and advances to the additional wait, while SIGINT skips it. Keep responsibility with the existing wait owner to preserve Engine's synchronous I/O-free design and completion protocol without adding Effect/Event variants. Revisit if a separate host needs intermediate undo/alternate notifications during the wait or state diverges during the additional wait.

- For a global read with diagnostics, all 6 Native pairs differed. Add the change from the starting line count and finish with one ACK, without adding a generic history report. On interruption, add an Interrupted line for global only. Keep the 2 preliminary Ex assertion failures and later passes in those 2 and all 6 real terminal cases.


### Prepare filter input before W10

- Native do_filter proceeds to u_save after temporary naming and input creation. Effective EACCES injection produced 0 warnings and seq0 in Native, and 1 warning and seq1 in old Root. Represent the I/O boundary with PrepareFilter/FilterPrepared, keeping successful resources in Root by token. Engine proceeds to warning and undo only on success. Existing success tests only add a preparation-complete Event and keep their original assertions.
- PreparedShellIo and PreparedFilters own the private directory, input, and Command, and take them once for execution. Verify execution after changing input to different bytes and 0400, and test drop, duplicate, and stale cases to detect recreation and premature child launch. Match request/window/buffer/version and ignore early FilterDone during Preparing/WaitingReadonly. Release pooled resources on Ctrl-C or clearing a stale warning as well.
- On input failure, retain both Native E212/E482 lines and ACK. Send multiline IOerror to existing history output and use the same aggregation for global. Avoid early printing and ACK in interactive Root and keep the footer from reappearing after closing the display. Preserve the differences in all 4 original real terminal pairs and the new View failure before fixing them.
- The 0500 TMPDIR fixture never exercised Root because it always uses safe /tmp. A permanent test injects EACCES with a C shim at the real input write-open on both sides and verifies its target, one call per side, and cleanup of private resources. This works even as root and preserves the existing /tmp policy and dependencies.

- In 7 additional observations of supported <silent> mappings, Native had W10=1 every time, while old Root had 0. Remove the guard that applies input echo suppression to warnings and preserve the original silent attribute in pending work. The 2 old tests assumed immediate completion without warning, contrary to Native. Keep input, text, duplicate-warning, and command-completion assertions, and add completion steps for warning and substitution reports. Verify independently with 2 new Rust tests and 14 permanent differential/Main 21 cases. Keep the unimplemented Ex :silent modifier open separately.
- If ro is cleared before preparation succeeds, make the same undo reservation in the success branch that needs no warning, preserving the empty Read undo. This follows the new Engine test failure comparing seq0 with expected 1.


### Additional fix for temporary naming failure (verification in progress)

- A tempdir failure in 1!cat exposed a regression where ] changed because this work moved it earlier. Resolve it before committing the current component. In Native ex_cmds.c:1137-1141, tempname failure prevents buf_write, and bufwrite.c:778-782 updates operation marks only as writing input starts. Give FilterPrepared failure neutral information on whether an input write was attempted without inferring stages from error messages.
- Prepare all temporary-file Read/Replace/Write requests first. Root reserves the private directory before encoding input and reports write start for subsequent input preparation failures. Engine sets Write/Replace operation marks only on success or failure after input writing starts, and reserves Read/Replace undo only on success. Write creates no warning or undo. Keep the existing pipe path.
- Preserve old tests' RunFilter, text, option, and history assertions, adding a successful PrepareFilter Event only where required. Before making changes, save the current phase's source712/binary270 and all gates and comparisons. Keep those results tied to that phase. Reverify E483 display, undo, and marks and the original E212/E482 and success corpora.

- Implemented this approach and confirmed parity in the original 4 plus 10 additional E483 states and the original 6 Main cases. Retain Root's existing prepare_shell_io_files API and share a function that can accept an already prepared private directory. FilterPreparationError carries only the original IoError and input_attempted, keeping OS resources out of Engine. Add the preparation-success protocol at 20 sites in 12 old test files, preserving the RunFilter, text, settings, and history assertions. The new shared helper itself also asserts token/pending/RunFilter.
- For global E483, Native emits the command, error, and ACK, so send even a lone error before input to existing global history aggregation. Keep the regular command's E483 footer separate and avoid an early Root ACK. Evidence is from 8 new Main observations and an actual history_output failure in 1 valid Ex test that processed ContinueInput. Exclude the initial Ex exit 101 due to incomplete fixture setup from the evidence for the fix.


### Filter input write/fsync/close and the read marker after failure

- Native still syncs and closes after an input write failure. Based on bufwrite.c's errmsg assignment order and 48 actual injection cases, prioritize close E512, sync E667, and write E514 in that order. Rust File Drop cannot return close errors, so transfer input ownership with into_raw_fd and have Root close once and check the result. Compare actual syscall order for individual and combined failures with a C shim and independently check the child launch marker, original file, and private-directory cleanup.
- Bundle the Native diagnostic with filename, the 2 damage-warning lines, and E482. Use existing multiline history/global output without adding an early Root print or ACK. The initial test assumed E514 on close, contrary to Native observations. Correct it to E512 and verify combined failures where the later stage takes precedence.
- Failure after attempting the input write consumes the no-EOL read marker. This follows 4 Native save pairs where only Root omitted LF and a valid new Ex failure. Use existing neutral input_attempted stage information instead of reading diagnostic text. Also observe 4 create/tempdir controls, confirming failures before attempting input creation retain the marker.


### Input preparation worker and Native interruption points (design after 0ee9ec7)

- Fixed constraints are synchronous, I/O-free Core/Engine, OS resources owned only by Root, Vim 8.2 observations, and retention of existing byte/codec/pipe/readonly corpora. The previous turn made progress with 2 commits and 4 real Ctrl-C observations and the overall goal remains active. Decide from existing policy and the reference implementation without questions or external messages.
- Native bufwrite.c uses an 8192-byte buffer and calls ui_breakcheck after a flush filled by adding an end of line, skipping flushes in ordinary data and the final short flush. Letting Root Main interpret Ctrl-C first and always cancel would prevent child launches on short input. Have the preparation worker poll the raw fd at these checkpoints and retain ordinary input for after completion. Preserve existing encoding conversion chunk boundaries instead of using arbitrary encoded-byte intervals.
- Main does not read the same fd during preparation and receives events such as completion and resize. The worker returns PreparedFilter via a private completion channel, and Main stores it in its existing pool. Keep File/Command/Thread out of Engine Event and preserve clear ownership without sharing the entire pool. Cancel and release resources for stale buffers or requests, and cancel and join on exit.
- If preparation consumes an interrupt, skip the child, W10, and undo and display Native's Interrupted, damage warning, blank line, and Interrupt ACK. Use a neutral interruption result to distinguish consumption of the no-EOL marker independently of message text. Forward unconsumed Ctrl-C on short input in the same order to the next W10, child, or normal input.
- Build in this order: (1) preliminary tests for prefetched Ctrl-C and post-W10 reports, (2) input-writer chunk/checkpoint plan and controlled API, (3) worker, raw input ownership, and shutdown cleanup, (4) neutral interrupted completion and display, (5) extend the 4 Native pairs with boundary, codec, NoEOL, global, and typeahead cases, then run all gates, regressions, and audits. Revisit if short input aborts, codec bytes change, or duplicate reads or uncollected workers remain. This orders the remaining M3 input interruption work within the full goal.

- Short-input controls with no input showed that the original-range count report was missing on writable buffers regardless of Ctrl-C. Correct the earlier hypothesis that only Ctrl-C suppresses reporting and connect the normal success report for default report=2 to Engine. This is separate from Root consuming prefetched input after the child exits. New Engine tests use tempfile and pipe with 1–4 input lines and 1 output line to verify original-range counts, text, undo, and no ACK. Variable report and other long reports remain open. Keep existing corpora and expectations and retain the original 10 inputs in the 12 Main pairs.

- Among 18 additional Main boundary cases, Native retains the typed command in the footer only for noro with 1/2 lines. The original 12, ro boundary cases, and noro 4-line report match. Preserve displayed cells from existing completed_command_line_echo without reconstructing text from keystrokes. Reuse its silent behavior, control-character notation, full-width text, and inter-cell spacing, retaining the original text cursor. When no typed echo is available, as with direct Engine APIs, create none. After all 3 existing groups run to completion on the frozen phase, add a preliminary typed-key test and expect these 2 differences to disappear.

### Ownership of Native filter input chunks

- Split pre-conversion physical bytes every 8192 bytes and check only complete chunks filled at end of line. A flush filled by the Dos CR alone does not trigger a check. Write BOM separately without counting it toward the input buffer position. Retain the existing double pass and rest/shift state for Latin1/Unicode/named conversion, adding only ownership of cumulative output positions for actual conversion chunks. Stateless Japanese conversion carries an incomplete UTF8 suffix to the next chunk.
- Shared ShellInput owns converted bytes and write/check positions for both Root PreparedFilters and snapshot execution. Regular-file encode_output, the public raw-byte shell API, and pipes retain their existing paths. The writer calls the control callback only after completing a designated chunk. Skip BOM, ordinary data flushes, and the final short flush. First align actual write boundaries with synchronous no-op control, then pass the same callback to the worker. The preparation worker, input during the CPU conversion checking pass, and neutral interrupt results and display remain open.


### Filter preparation worker completion order and interrupt display

- Pause Main's input acquisition while the preparation worker owns the real fd to prevent concurrent reads. Send the owned result to a private channel before sending a neutral Event via mpsc. Engine processes completion only after Main receives the result, joins, and registers it in the pool. Start a subsequent worker only after joining the preceding one and centralize cancel/join on shutdown in the resource owner's Drop. Add no shared Mutex for the existing Editor or resource pool.
- Use 4096 bytes to match pinned Native INBUFLEN with FEAT_JOB_CHANNEL/CLIENTSERVER. Ctrl-C or any of 4 modifyOtherKeys forms in a packet discards surrounding typeahead, while ordinary bytes return to Main. Unconditional cancellation outside write checkpoints would break Native's child launches on single lines of 8192/140000 bytes. Input during the CPU conversion checking pass remains open.
- Comparing 28 real terminal pairs including intermediate frames showed that the cursor alone remained in the text during preparation and 2 global pairs ended diagnostics with a blank line. Match Native observations by retaining echo and moving the cursor to the beginning of the command line during preparation, and changing only global interrupt diagnostics to end with Interrupted. finish_filter may advance through global completion within drain_input, so finalize diagnostic lines before calling it. Preserve ordinary blank lines, the no-EOL marker, no child launch, save, termios, and existing failure precedence.


### Conversion checking pass and the active-screen viewport

- Native checking_conversion also calls ui_breakcheck when a physical end of line fills a chunk. Verify with a C fixture delaying only ISO-2022-JP output iconv once and actual fd write/fsync/close traces. Track converter direction in thread-local state to distinguish it from read iconv. Native did 0 input writes on interruption, while old Root wrote 7×8192. Pass the callback into the checking pass, keep conversion state, and return a neutral interrupt before input creation. Preserve the order of errors in the same chunk and later chunks.
- Typing 😀 farther down before filtering showed that Root's viewport already differed from Native at G/Go. Reconstructing the interrupt background alone cannot fix this, so address background preservation before preparation and real terminal viewport updates separately. Native's screen_invalid branch sets topline to the cursor line, while the existing headless render API and tests remain. Main uses active-screen prepare_interactive and advances only display position after each Event.
- Keep the first 24 active-screen Native PTY conditions and expand to 150. The scroll_cursor_bot boundary counts lines above and below and depends on more than the distance from the cursor to the old window: 35G lands at the bottom, while 36G/45G center. Headless -es size settings kept the screen inactive and height at 23, so exclude them from real terminal evidence. Suppress the mode banner for four-column observations to avoid hit-enter. Verify Go, interrupt, and background at normal 80×24 separately through all Main/Native frames.
- Rendering bytes were sometimes queued in the PTY before the CPU entry trace but still unread by the observer. Drain both sides for 0.05 seconds within the injected 1.2-second pause and preserve all frame and cursor comparisons. When waiting for exit, recheck the predicate if normal exit occurs between evaluation and poll. Preserve all expected values, inputs, and timeout limits.

- Combining Go, global, and conversion interruption left 2 background-only differences beyond the original 30 conditions. With a provisional Core task background snapshot, the display viewport was retained but Renderer updated the actual viewport, which global history then reread. Deferring viewport updates during preparation moved the new View L22 versus L39 test from red to green and matched both Native pairs. In an independent tree, reverting the 3 provisional Core files to baseline still passed all View tests and both Native pairs, so remove the background snapshot and dedicated finish argument. Use the existing input and buffer version boundaries without adding Core/Event state. Add 4 interrupted and ordinary-success EOF display pairs, expanding the permanent corpus to 36 with the original 30 first.

### Variable report and redrawing replacement filters

`report` is a global integer. Negative values fall back to Native's 1 instead of resetting to default 2. Add `BelowMinimum::Value` to existing option validation without a parser-specific branch. Compare values, scope, queries, and partial failures across 35 Native settings and Ex unit tests.

A short-filter real terminal comparison found that only Root retained the footer after ordinary completion reduced the line count. Native gdb observations showed msg_scroll=1 just before do_filter reporting and keep_msg=NULL in the main loop after reporting. The report was emitted and then cleared by line redraw. Preserve Engine's existing message contract and have Renderer track rendered line count and buffer/version to reproduce temporary footer clearing. Keep the original 40 comparisons and add 40 that preserve line count. Revisit the rule with additional Native physical screen observations when expanding to wrapping, long output, resize, or other report paths.

### Readonly substitution report threshold and counts on interruption

Include ordinary typed input in count evaluation as Native do_sub_msg does. A substitution inside global is generated input even when the outer global is typed, and omitting its report preserves W10 and the outer command's ACK. The first prototype used the outer typed attribute for global, but Native's real screen for a single line with 3 substitutions and report=1 showed only W10 plus ACK. Handle singular forms in the formatter because a threshold of 0 allows them.

Native's interruption count can include replacements not applied to the text. Ordinary substitution constructs the first line's result before W10 in u_savesub. Even when SIGINT leaves the text unchanged, count that line's replacements and 1 line. Convert the existing task's counts at warning time to an owned string and display it after existing interruption, background, and undo processing. Keep the reported changes separate from text edits. Share threshold lookup with filters and keep the existing filter type and lower-bound behavior.

### Global read line counts and missing lines in Native ACK rendering

Ordinary readonly global read uses history_messages, while only a diagnostic read uses readonly_read_report.complete, so the previous fixed >2 check on the latter missed ordinary reads. Record successful file reads with a filename report and their buffer and compute the net line count at global completion. Verify 96 new conditions for reads with and without diagnostics, 6 thresholds, insertion of 1–4 lines, and subsequent delete. A diagnostic cancels bar continuations differently under headless silent! and ordinary real terminal input. Use ordinary input as the reference.

Keeping the original 15 pairs allowed correction of 6 report-time differences, with 4 remaining immediately after ACK. Native emits CSI 2 L at the top, then draws only abcdef and added and does not send next. A small ANSI replay independent of vt100 agreed on all 23 text rows, and Ctrl-L restores next. Saved contents matched from the start, so leave Core text intact. Keep the regression script with assertions for all phases, without observer normalization or condition exclusions. The new script currently fails in 4 conditions, and CI registration remains an open checklist item.


## Native partial redraw after a message

Following Native Vim 8.2.3995 drawscreen.c/update_screen and win_update plus real terminal observations, retain display cells and approximate botline in View after global file read ACK. Keep screen-only missing lines out of Core text. Core's LineChanges are notifications, Engine's generations and history policy are neutral data, and View owns cells. Retain the stateless render API. Challenge the design with 15 exact conditions, 8 additional conditions, and Ctrl-L, and revisit if Native observations show different retention conditions. Report retention during motion after undo remains separate implementation work outside intentional differences.


## History messages and display position validity

Native screen.c requests cmdline redraw on actual line scrolling, while text-only redraw leaves visible history messages. Reject clearing messages based only on buffer version given ro/noro x/r/J observations. Keep the history footer in View and use line correspondence to detect scrolling. During ordinary undo, use correspondence only to judge the footer and retain logical rendering of the text.

Ctrl-L and resize both invalidate cells but differ in Native position validity. Separate Engine cell generations from geometry generations based on w_lines/topline/botline/cursor observed with gdb. View scrolls again only once when approximate and actual bottom differ and retains the settled location even across two prepare calls. An insertion cursor at end of line does not extend the text row. Revisit if existing full-phase or 24-line comparisons or additional Native observations establish another validity transition.


## Initial load report name versus buffer name

In 15 Native Vim 8.2.3995 counterexample pairs using an absolute startup file with HOME=cwd, the initial report was "~/source" and cwd shortening of the buffer name stayed active. Preserve the existing startup_filename decision and assertions. Root passes the argument's original spelling to Engine as a separate Path, consulted only by the initial load success report. Manual edit, actual file path, and buffer number/name keep their own values. Shorten HOME by component prefix comparison on the neutral Path from Root, keeping environment and filesystem reads out of Engine. Revisit if additional Native observations show different labels with cwd changes, links, or startup configuration creating text or names. These unverified paths remain file MVP work outside intentional differences.


Adding the initial report uncovered a regression where View's MessageCache revived a stale file report when macro recording started and ended between renderings. Isolated it through 19 passes and a normal-macro failure in the existing 20 interactive cases, 2 independent record cases, and new View controls with and without intermediate frames and movement. Signal recording end by incrementing existing command_line_redraw_generation. Reuse Renderer generation checks and preserve input and SIGINT behavior. Revisit if other temporary mode displays show new lifetime differences with Native. The display difference 150ms after i+Esc also reproduces in the old executable and remains open separately.


## Completion criteria for More/read observations

In the final tall-space regression, all Native phases matched the prior run, while Root was still redrawing 250ms after SPACE and the observer captured an empty footer, causing the next ACK callable to choose empty input. Text and saved contents matched and ACK appeared immediately afterward. A control stopping Root for 400ms reproduced the race. Waiting for the Enter prompt with the existing 10-second wait matched all screens, keys, and saved bytes. Add optional following_ready to the observer without extending fixed sleeps or normalizing screens. Use it only when the existing independent count formula says SPACE completes all 40 items. Other calls retain the original default path. Revisit if another asynchronous response observation has a Native counterexample. Arbitrary mixed read/filter behavior remains open overall.


## Earlier keys and the standalone ESC deadline in the same raw read

Sending i+ESC in a single raw read after initial open made Root reserve the 1000ms Normal mode deadline before processing i. After entering Insert mode, timer_dirty was false and the 25ms provisional display was never selected. In Root's InputState.timer, invalidate the old deadline while an unresolved standalone ESC coexists with ready keys, and leave it dirty so it is evaluated after earlier keys are processed. Reuse existing buffer ID/version checks for same-slice text edits without adding a mode cache or Engine I/O. Preserve the existing timer contract and assertions for partial CSI plus ready keys. Revisit if other Native typebuf slices, generated input, or late codes show different transitions.

To observe the provisional display, add optional settle_command_escape=True to the observer that waits 1.1 seconds by default for ESC in a command. Set it to False only for new same-packet cases. Preserve existing callers and the 12 old conditions. The initial added comparison overlooked the wait, sampled after expiry, and incorrectly inferred immediate Native resolution. Record the void full row and correction. Separately verify the original 150ms red/green and recovery with a late code before the deadline.


## First line operation in startup configuration and argument materialization (diagnosis)

The existing path associates only the argument name with a modified buffer after configuration ends, losing subsequent lines from the existing file. Pin saved bytes for 11 ordinary Native PTY conditions and confirm 6 Root mismatches and 5 matching controls. GDB showed entry to open_buffer from the first insertion's ml_replace_len and line addition's ml_append_flags. Consider requesting Load from Root during a prepared Native line operation and then resuming, rather than opening everything before configuration or appending a synthetic tail afterward. Implementation has not started. Record outstanding questions about the precise suspension boundary, undo, and reports in docs/startup-lazy-load-plan.md.

In headless Native, fileio.c exmode_active moves the cursor to the end after loading. Ordinary PTY starts at the top, producing different saved results for multiple settings and following 101ASCII/Unicode input. Mark the initial 11 cases that reused headless values for PTY expectations as void and retain partial results and both observation sets. Revisit on new ordinary-terminal counterexamples for line operations, input batches, or names. Keep implementation work open outside intentional known differences and items awaiting human verification.


## 2026-11-11 Lazy argument loading during startup configuration and initial screen

Revise the earlier rule linking only the startup name and metadata to the buffer edited by configuration, based on ordinary Native PTY observations. Native enters open_buffer from a prepared line replacement or addition, reads subsequent lines, and uses them in the same normal command and the next setting. Engine pauses the prepared operation and existing queue, then applies Loaded and the line operation in order in the same undo group after Root's asynchronous Load. Undo restores the pre-load empty buffer. Keep I/O out of Core and reuse the existing find scan and checks for missing-file recovery candidates. Candidate checks alone never open backup text.

Separate file reports during configuration from ordinary source diagnostics and acknowledge them on a blank canvas before the first text frame. Add only an initial-screen origin to existing HistoryOutput and preserve the general pager and interrupt_input. Compared full screens, ACK, and bytes in 25 Native conditions, including the old 11 and explicit edit, movement, 20/40 columns, Directory, character Ctrl-C, OS SIGINT, and long names. For timed undo output, use a fixture that fixes only time/CLOCK_REALTIME to 1000 in both child processes. Verify Rust SystemTime and actual Instant progression separately. Keep product clocks and input deadlines unchanged.

Directory is Native fileio.c NOTDONE, distinct from FAIL, which stops ml_replace_len. Distinguish a skip notification that applies the prepared edit from Root's regular load failure or a recovery candidate error. Actual permission failure discards the first insertion and brings W10/readonly. Keep ownership of the warning and subsequent input open. Revisit if the boundary or output ownership differs from Native for later input in the same normal command, other first-line operations, read failure/readonly, early filename, cancellation, or resize. Local success leaves the file MVP and overall goal open.


## 2026-11-11 Unloaded argument names and Ex undo save ranges

Running edit %/#1/%:p or omitting the argument in startup configuration makes Native open the unloaded argument name during configuration. Root looked only at existing buffer_names, reported an expansion error, and opened it after configuration. Pass the path in the reservation and pending Load request as a fallback to the name lookup API, without creating actual file state or text merely to resolve a name. Clear the reservation once explicit edit starts regular I/O, then establish name, codec, and metadata through regular Load. This fixes name lookup and explicit edit. Implicit read/write and other first Ex line operations remain open. Revisit with counterexamples for name resolution, buffer switching, failure/cancellation, or an alternate with the same name.

Comparing ordinary Native PTY with GDB stacks for u_savecommon/ml_append_flags/ml_replace_len showed that undo for read leaves abc, 0read leaves end, and substitution leaves an empty first line plus subsequent lines. This follows their distinct saved ranges: ue_bot=0 through the end for read, ue_bot calculated from the line-count change for 0read, and fixed newbot=2 for substitution. Reusing Insert undo to return to empty or opening the whole argument before configuration cannot preserve this contract. Keep the 10 new cases as valid red tests with independent expectations, then design and verify Core's pure line save/undo entry and Engine's asynchronous pause/resume. Root retains filesystem ownership. Keep unimplemented work outside intentional differences and items awaiting human verification.


## 2026-11-11 Separate pre-load line saves from physical change notifications

Native's first read/0read/substitution include different portions of Loaded in undo according to u_savecommon top/bot/newbot. Keep the full byte inverse recorded by ordinary Core apply and add prepare_line_undo/apply_with_line_undo for the saved line range. Reserve line contents, saved line_count, fixed/dynamic end, and Snapshot/version/header. Validate the post-load physical Transactions in a working buffer with a shared Rope. On publication attach only the saved range to undo/redo and return physical ChangeNotice as before. Keep I/O, codecs, and filenames out of Core.

Require that the saved entry has no preceding byte edit and publish no text, marks, version, or history if the reservation is stale or a later edit or endpoint is invalid. Keep an empty header after dropping the reservation for Native failure and empty-read cases. Restore Native EMPTY only if text remains empty after restoration. Verified the Core contract with 13 new cases, 1837 Rust tests, and all 8 gates. Root/Engine do not use it yet, so 10 permanent differences remain. Next wire owned read suspension and resumption from 4 valid red Engine cases in a separate workspace. Revisit with Native counterexamples involving other save ranges, multiline first physical operations, or readonly/cancellation.


## 2026-11-11 Startup read continuation and save-completion observation boundary

At the first startup read append, distinguish the completed read and unloaded argument as separate I/O operations. Put a boxed continuation that owns the original read request, Loaded, empty attribute, and PreparedLineUndo into the second PendingLoad. After argument load, apply the physical Load and append to Core and return to the original read's Ex continuation. Empty or failed reads issue no second Load and keep the reservation and empty header. Cancellation covers both stages. Preserve recovery and round-trip warnings, argument codec/meta/readonly, read ++edit override rules, and shared HOME shortening for report names. Native's nested read places the change mark on the first appended line and includes added argument lines in the operation end and report counts. Revisit with counterexamples for other first operations, marks, multiple reads, cancellation, or codecs. Unloaded global, fixendofline, substitution, and permission remain outside this unit's success.

A preceding :w in history UI verification requires more than matching source bytes to establish completion. Delaying directory sync after rename by 700ms reproduced post/ACK still occurring during save in both old 6a and current CLI even though the text was saved correctly. Also wait for the cursor to return to the text under the existing 10-second deadline. Preserve the original 44 conditions, keystrokes, comparisons, and 400ms pre-write delay, and add directory-delay controls for ex-number/global-zero-time. Archive the initial 27-group UI failure and unreached later stages separately from later successes. Revisit if the same text cursor appears before save completion, and keep the condition-based wait instead of a longer fixed sleep or retry.


The readonly read PTY observer also requires more than release of warning ISIG to establish asynchronous Load completion. Keep the original 12×3 conditions, keystrokes, warning timing boundaries, and all comparisons. Within the existing 10-second wait, wait for hit-enter for diagnostic reads and cursor return to the text for ordinary reads. Delay only the second source read by 700ms and compare full screens, ACK, independently expected saved bytes, original files, exit, and restoration for 4 pairs and 8 observations covering ordinary read, ordinary/QUIT diagnostic reads, and bar cancellation due to diagnostics. Reproduce premature capture on Native, old 6a, and current CLI, keeping condition-based observation. Retain the read1 failure and unreached later stages from the final 27 in the original records.


## 2026-11-11 Ownership of prepared text in startup substitution

Let PendingLoad own the planned lines for ordinary line substitution. The Ex executor takes the Load effect once and attaches the original bar continuation to defer_ex_after_load. Use the substitution prepared for the original empty line without searching Loaded text again, and preserve Native's different undo ranges for plain and split substitutions. Core production code needs no changes: combine the prefix save and ordinary Save for the post-load tail. Passing the prefix through Substitute notification violates the original line-boundary assertion, so distinguish physical load/prefix from whole-line replacement. Pin cursor and operation range with Native marks8 and multi10 states. Use original Loaded information for the success report and ACK via the existing Root path. Keep bar continuations canceled on cancellation, failure, and late arrivals. 1865 Rust tests, all 8 gates, 10 ordinary PTY cases, and the old 40 passed. The pinned 28 groups and final audit remain pending. Confirmation, multiline regex, special joins, and combinations with codecs, print, or recovery remain open and are reasons to revisit. File MVP and the overall goal remain open.


For read/filter differential observations, pass the expected presence of W10 for each fixed case without inferring it from 80+120ms of raw output. Of the current 102 conditions, only 6 read-global cases where /^a/ matches no lines lack a warning. The other 96 have one. Check this against all 102 Native states from the previous commit. A control that stopped Native for 300ms immediately before command injection confirmed the assertion failure when W10 arrived after automatic classification as False, and success with explicit True and the original 10-second wait. Keep the shared helper, inputs/corpus, all comparisons, no-warning assertion, and deadline. Only make caller expectations explicit. Keep the original failure's tail raw and later control's complete raw distinct, since the latter does not recover the missing original.


## 2026-11-11 First global pass for an unloaded startup argument

During startup configuration in Native Vim 8.2, an unloaded buffer has 0 logical lines and global's first pass selects none. Using Core's one dummy empty editing line directly would incorrectly execute g/^/ or v/x/ and trigger argument Load. Set the scan end to the starting line only while the startup reservation owns the current buffer and it is empty at version 0. Keep pattern compilation and history updates, and scan one line as usual in a loaded empty buffer. Verified with 13 Native states and Ex g/v controls.

Native's no-match report is smsg information overwritten by the file report after startup. Accumulating it as a Root configuration error creates an unnecessary Enter prompt. Identify only unloaded global reports by ownership match with the current message and exclude them from startup error accumulation. Reuse the same ownership check as existing edit_file_report_visible. Keep existing ordinary buffer reports. In 14 ordinary PTY cases with the original 10 first, full screen, cursor, all ACKs, saved bytes, original file, exit, and restoration matched. General information/error classification, loaded global report wording, and other startup operations remain outside coverage. Revisit if subsequent configuration or switching buffers gives a counterexample for information retention.


## 2026-11-11 Prepared startup put plan and whole-buffer undo

In Native startup configuration, characterwise put replaces the first loaded line with prepared characters, and linewise put inserts before or after the first loaded line. Both undo to the entire pre-load empty buffer, distinct from the saved range of ordinary line substitution. Give PendingLoad ownership of PutPlan and join Loaded Save to put Continue. Reuse normal put's final Transaction, marks, and cursor without rereading the register after load. Keep Insert record/insert_undo_saved separate from put. With 20/30/31 states prefixed by the original 13 Native cases, 6 new Ex cases, and 23 ordinary PTY cases prefixed by the original 14, verify text/undo/cursor/marks, Load cancellation/late arrival/failure/duplicate, register ownership, options/meta/readonly/round-trip warning, and actual saves. Combinations of blockwise put, recovery, and codecs remain unverified or unimplemented. Overall put and file MVP stay open.

Native modified is 1 for empty/black-hole registers and 0 for absent registers. Correct the added test's mistaken version 0 expectation using the original Native result, and preserve the product's empty-put path. Document that only tool output and progress records remain for the additional failure, with no separate file recording source and stdout. Revisit for blockwise, original bytes or codecs, mid-command cancellation, or another window.


The first 28 startup-put differential groups yielded 27 passes and 1 undolist saved/before failure. Preserve complete Native raw output. An independent control delaying only Native's second fsync by 600ms showed the original fixed sample caught the filename mid-display, and waiting for save completion plus cursor return to text matched the full Root screen. Keep product put and history logic unchanged, adding only a known save-completion report and text-cursor wait and an independent saved-byte assertion for undolist observer's saved phase. Retain the original 42, all comparisons, and time thresholds. Archive the original failure separately from the corrected affected group and delay control.


## 2026-11-11 Ownership of startup blockwise put input and pre-load line saves

Characterwise and linewise plans cannot represent Native inserting later block rows into loaded text. Add a separate BlockPutPlan variant owning register/count/direction/width and columns/ambiwidth. Process the initial empty first line with the same input and apply subsequent rows to Loaded text. Share ordinary padding, insertion, overflow, mark, and cursor calculations without exceptions in Core/View/Root I/O. In 39/41/43 states prefixed by the original 36 and 9 new Ex cases, verify empty/Tab/count/Unicode width, register/ambiwidth changes while waiting, cancellation/late arrival/failure, and precedence of metadata/readonly/recovery warnings.

The first 12 real-file comparisons differed only at the end mark after undo, with Native on line 2 and Root on line 3. Normal block line saving after load added min(rows+1,loaded line_count)=3 to Core LineChange aggregation. Save the original buffer before loading and skip the duplicate save on resumption, preserving ordinary caller saving and the Native mark. Keep the first full raw output, all 12 cases, and source. After the fix, 12 cases and 13 with added redo matched text/cursor/marks/modified/options and actual saved bytes. Add the 13 differential cases to CI and make the new ex-driver entry opt-in with true. Full codec combinations, other startup operations, and M3–M5 remain open. Revisit on complex original byte or width boundaries, multiple buffers, or cancellation counterexamples.


## 2026-11-11 Complete keys in post-EOF ACK and Normal mode half-screen movement

Reading raw ACK after accepting a missing newline while waiting for end of line delays standalone keys. Reinterpretation or automatic Enter insertion also changes split UTF8 and subsequent input. Let existing InputState own input until a complete key and pass keys not consumed by ACK to Main with decoder state intact. In 11 Native conditions, verify empty text immediately after :, ACK retained until split UTF8 completes, and subsequent mapping and burst continuation. Applying this to the SIGINT canonical ACK is outside verification here.

Ctrl-D passed through ACK was unimplemented in Normal mode. Keep the case and implement Window's half-screen count and screen-line consumption from Native move.c. Compare logical lines and wrapping, numbers/Tab/Unicode/control characters, and end-of-file cursor motion in 8 Native conditions. Add independent regression for @ on an incomplete bottom line and stopping subsequent macro input at EOF. Ctrl-U and combinations with skipped lines, resize, and Source remain open. Revisit for long lines, other buffers, special widths, or combinations of initial ACK with search or resize.


## 2026-11-11 Remaining bytes in canonical confirmation records and subsequent Source

Even when one answer character ends confirmation, remaining bytes are ordinary input from the same record and must be preserved. Root owns a VecDeque and the newline attribute, sends one answer at a time if another question follows, and feeds remaining bytes to existing InputState once after configuration finishes. Compare yx/newline/split UTF8, the next record's answer, and Source's subsequent normal and quit in 15 Native conditions. Pin save expectations for the initial 8 probes after Native observation and retain all comparisons and original failures.

Consume an intervening Load report in the next question without scrolling again at the final ACK. Keep the new-file report for ordinary read. Confirmation acceptance clears New and scrolls, so use a separate Read variant without inferring report origin from current buffer metadata or string suffix. Following Native msg_use_printf/msg_clr_eos_force/gotocmdline, separate real-frame report scrolling from the previous text's logical cache. Keep the cache even if the display below the last physical output cursor is erased. Standalone Quit requires no ACK and returns before starting the full-screen terminal. Revisit with counterexamples for resize/interrupt, multiple Loads or buffers, or long questions and reports.


## 2026-11-11 Size, real terminal, and cache differences during multiple confirmations

Native screenalloc(doclear=false) copies old_row=new_row+(old_rows-new_rows) into each new cache row. The real terminal display stays at the top left. Clipping both in the same coordinates changes text, tildes, and the cleared area after resize. Root reads size at the next question after a canonical record completes and at final ACK. View bottom-aligns only the cache for comparison. Use the same diff scan for NonText blank attributes and the last physical text output position.

Cooked echo and the filename prefix at the start of lazy Load are absent from the logical cache. Preserve them without resending an entire Frame at the next question. Emit prefix/report to the real terminal before differential rendering, then clear from the same output position as Native msg_clr_eos. For SIGINT ACK during confirmation, the raw scope also takes ownership of complete keys and passes them to Main. Specify CR/LF in diagnostics. Final verification across 103 Native comparisons including 16 new ones and 11 configurations checked screens/attributes, cancellation, saves, and restoration. Initial I/O interrupt remains on the old path. Revisit for ACK resize or combinations with long names/text or multiple Loads.


## 2026-11-11 Literal CR in replacement strings and initial observation state

Native vim_regsub_both copies ordinary CR to line-splitting output, escaping only quoted CR and captured CR with backslash. Changing shared case::write_quoted would affect captures and filenames, so convert ordinary CR to the existing internal newline only in Replacement compilation for buffer mode. Keep original CR in stored history source. Headless Native starts with an undefined previous-position mark, unlike the Normal Editor default. Run normal m' first on both sides for Source comparison and compare all 71 marks. Preserve the old 6 observations and establish initial values through the fixture.

Confirmation PTY raw output with CSI stripped lacks characters reused from the same cell in the previous frame. Keep the original 145 cases, pass all received history to the terminal parser to identify the question, and also require cursor-show in the new fragment. Both executables, before this fix and current, reused l at the same position. The old raw test returned false while the complete frame was correct. Preserve save/restoration checks and the 10-second deadline and record all raw output, question frames, and intermediate failures. This changes the observer only. Native UB10 remains unresolved. Revisit if literal control characters, history expansion or quoting, or incremental terminal observation reveals a counterexample.


## 2026-11-11 Window addresses and trailing count for quit

Native quit uses EX_RANGE/EX_COUNT and ADDR_WINDOWS. Leading 2q! yields E16 with one window, while q! 2 uses a positive count and closes the last window. Replace Root's blanket range/argument rejection with validation in M3's existing single-window domain (current/last=1), and accept trailing nonzero digits as a count. Keep Native's selection of the single window without converting huge counts to usize. Reuse the buffer line-range resolver's offset calculation, but reject mark/search in lookup and preserve Editor's current line. M4 will use the actual window list and selection. Revisit when implementing multiple windows, huge leading addresses, or interactive confirmation of reversed ranges.

In the 7 independent cases, the first prediction that 1quit! would be rejected was wrong in Native. Retain the original and correct the specification. normal! u | quit also includes the bar in Normal input, so the test input was wrong. A control using a newline to separate Ex commands confirmed exit after undo in both implementations. Silent Native automatically swaps reversed ranges, so use it only for that non-interactive behavior, outside evidence for Typed reversal confirmation. Keep existing PTY inputs, expectations, all byte/termios comparisons, and 10-second deadline.


## 2026-11-12 Input completion condition for the history timer observer

Finishing key delivery does not ensure a Native timer fires after the last Ex command executes. In 4 of 490 history cases, observations captured intermediate mode=c and the previous write still in the colon register. A control withholding the last Enter confirmed premature capture by the old observer and completion from an observer waiting for Normal mode and an empty input queue, using the same byte sequence. Set finish_normal_observation only for history so mapping, filter, and other checks keep their existing mode observations. Preserve the 10-second deadline, all 490 original fixtures, and all comparison fields. When using this flag for multiple modes or generated input completion, confirm the contract for the final mode. Revisit if a timer captures a pre-completion state even in Normal mode or a getchar(1) peek affects mapping resolution.


## 2026-11-12 Query configured input termcodes

Accumulate input code queries with ordinary option messages and share existing reporting and order. Native show_one_termcode emits a leading 4-byte t_xx or spaces, canonical key name, and a field of at least 17 bytes, so pad by bytes. Use the first name in pinned Vim's key_names_table as canonical and the existing pinned Native classification for character values and nonprinting characters. Queries preserve stored bytes, text/undo, and the input decoder. Native comparison also found wrongly accepted <C-Space>/<Char-0>; correct them and distinguish C-@/Nul.

TERM defaults live in Root input/profile.rs, and Editor's table holds overrides only. Wire configured-value queries here. Queries and reset for TERM defaults remain open. Next consider passing ownership of the defaults to Editor and verify against Native while distinguishing defaults from overrides. Revisit with TERM defaults, raw noncanonical UTF sequences, additional key notation, or real terminal multiline-output counterexamples.


## 2026-11-12 Ownership of initial, reset, and override termcode values

Native Ex mode can reset after setting term even when its initial code table is empty. The pinned xterm's initial 67 codes and the 188 obtained through reset are different sets. Initial Focus codes fail to reset, while F13 and similar absent codes can be added by reset. Give Editor two owned tables and separate initial and reset lookups. Prioritize explicit values, including empty ones, over initial values, and keep the decoder iterator listing only overrides. Successful reset becomes an explicit value, while failure reports E522 and retains the existing value. Keep termcap I/O out of synchronous Editor and store fixed Linux xterm-256color data in Root's profile construction.

Native's ordinary PTY initialization and vimrc both expose the initial 67 values, so have Root pass the profile before Startup. In 5 real Main pairs, verify initial queries, reset during startup configuration, adding F13, restoration from empty values, physical Up, and saves. Reset data includes the local termcap fallback from pinned Vim and ncurses 6.3.20211021. The fixed table's verification covers only this profile and does not cover other TERM values or dynamic term switching. Revisit if the terminal profile or termcap environment changes or the current boundary is inadequate for dynamic TERM changes.

Display also requires modifier_keys_table conversion. Match Native S-Home for #2 and unknown base name S-t_%5 for %c, preserving unknown names verbatim. Verified 15 additional forms such as xF/xHome against Native, leaving general modifier input syntax such as S-Home and full additional key-name coverage for the next check.

## 2026-11-12 Resolve modified key names in termcodes

Follow pinned Vim's find_special_key / simplify_key / extract_modifiers / find_key_option order. In addition to canonical display, key_names_table has name lookup that keeps the first matching alias. Convert S-Home and C-Left to dedicated codes and SC-a and M-C-a to character values. Reject leftover modifiers in C-S-Home/M-Up/C-Space and similar forms. Keep general input may_adjust_key_for_ctrl out of Ctrl-digit conversion.

Modified t_xx prefers a nonempty existing code, otherwise reads from the owned reset table. Retain the loaded base code even if the key is later rejected for remaining modifiers. Continue identifying direct t_xx and unmodified <t_xx> without loading. Other TERM values and dynamic term changes remain open, as do overall set and M3. Acceptance requires Native full-state comparisons and all gates.

The full-screen Main comparison showed View removing raw C1 characters in key names and shifting the next value 2 columns left. Native reserves 2 blank cells for 128/129/159 and names 155 CSI. Preserve the report string from the Ex comparison, reserving the 2 blank C1 cells only at rendering. Keep existing removal of C0 and similar characters. Verify with an independent real PTY and a preliminary View red test, separately from pending final normalization for special keys such as S-Home.

## 2026-11-12 Engine representation and recording for named special keys

Keep existing Key::Left/Right/Up/Down and similar variants, and preserve unrepresented 2-byte names and Native modifier masks in Key::Special. Root's check_termcode order is x alias followed by modifier_keys_table. Ex set uses KEEP_X_KEY, so it skips alias normalization and uses only the 75 shared conversions. Preserve the original int when a Native internal key exceeds 16 bits and has no conversion. Both sides of map preserve the key. Resolve raw t_xx if a nonempty existing code is present or the owned reset table loads it successfully.

Separate Native raw macro bytes from the text used by put. The trailing S-F5 code 10 and M-S-BS modifier 10 are inline LF in Vim registers and become NUL when pasted into text. Generate a Cow in register_for_buffer only for the 3/6-character Special sequences at existing recorded key positions, preserving other structural LF in ByteText. Keep record/replay and raw register bytes. Observe Native raw_lines and each register line to distinguish inline LF from structural LF.

This representation and mapping dispatch leave default per-mode behavior for unmapped Home/End and modified arrows open. Continue these as remaining M3 input work alongside other TERM values, mouse, and character modifiers.

## 2026-11-12 Home/End mode differences and redo modifiers

After passing Key::Special identifiers to map, handle Home/End in Normal, Operator, Visual, Insert, and Command processing. Native nv_home/nv_end use Control in the remaining mod_mask as well as dedicated Ctrl keys for file jumps. ins_home/ins_end use only dedicated Ctrl codes. Ctrl-kHome and Ctrl-Shift-Home therefore land at different positions in Normal and Insert modes.

Use the inclusive LastLineEnd motion for Ctrl-End to handle line-number count, pcmark, and operator range without substituting G$. For Normal movement, use existing goto and line-end paths in order. Operators resolve the range directly. Redo for a dedicated Ctrl code keeps that key. For jumps from residual Control, Native prep_redo saves only cmdchar, so restore an ordinary Home/End redo target separately from the initial execution target.

Insert Home/End end recording via start_arrow even when the cursor stays in place. Share existing arrow handling, ending recording on a stationary cursor only for Home/End. Command Home/End share cmdpos updates with Ctrl-B/E. Continue verifying pending g-prefix/keymodel behavior.

Native batched feedkeys and sequential Root Events batch Insert writes differently. In the new Core fixture, match existing native_state physical input at 10ms per key with Root key_delay_ms=10. The helper's SGR step and initial termcodes are optional and preserve the existing None path. Change marks under batched input and real application bursts remain separate work, with this timing limited to the fixture.

## 2026-11-12 Closing brackets in map and Native modifier values

Special key names in map read through > inside the 2-byte termcode and consume the closing > after both bytes. The set option-value boundary remains the first >. Pass the boundary choice to the shared bracket parser. Preserve ordinary characters, Ctrl-V quoting, and \|.

Use 16 for T-, pinned Linux Native MOD_MASK_META, in Ex parse/display and Root dispatch. Earlier Ex and Root both used the same incorrect 128, hiding the issue from mapping and physical input round-trip checks until comparison with Native raw macro bytes. Keep terminal SGR parameter9 and correct Root's internal value and the observer driver's T- value to 16. Keep the Crossterm META flag's internal bit value separate from the Native mask.

## In progress: Preserve character modifiers and raw mapping order

Use Key::Modified to preserve a Unicode character and remaining modifiers without packing the character into Key::Special's 2-byte identifier. Keep existing Control/Alt representations and register both Native primary and simplified forms in Ex definitions. In from_character, distinguish folding Shift into a character for S-a from retaining Shift for the primary C-S-a representation.

C-? simplifies to character DEL127, separate from the dedicated BS code. Native tries raw mapping before termcode lookup. Root's current boundary decodes before handing input to Engine, making the two mappings indistinguishable. Keep character modifiers open overall until this ordering is implemented. Removing the kb binding based only on whether DEL has a mapping loses fallback when a raw prefix fails. Next specify how the selected owned value drives typed recording and width updates.

### Decision to retain raw candidates

Keep the original raw sequence and candidate for completed termcodes together in Event::TerminalInput and check raw first per InputQueue segment. If raw matching fails, substitute the candidate once and retry mapping. If a mapping consumes part of raw, invalidate the original candidate. Queue ownership allows fallback when the prefix fails or times out, unlike removing bindings based on a predicted mode. Track typeahead width through typed split/normalize events.

Immediate raw priority during partial arrival and generated-input termcode resolution remain open. Continue implementation with those requirements and all M3 exit criteria.

### Constraints added from Native verification

On ordinary raw prefix mismatch, convert the candidate and retry mapping. On a timeout, Native skips termcode conversion for that pass. Distinguish these cases in MappingStep. The first timeout unit expectation differed from Native and was corrected using real PTY and source evidence.

Also, after set t_kl=al, al in a Native map definition becomes Left. A design that always prioritizes exact raw matches must still perform definition-time replace_termcodes. Physical character/modifier input also passes through mapping and merge_modifyOtherKeys in an order separate from Ex extract_modifiers. Keep the new preliminary red cases and continue implementing both.

### Implementation results for definition-time replacement and received modifiers

Raw termcode replacement in Ex definitions matches the entire remaining suffix instead of looking up a prefix. The effective table overlays initial values with overrides, including empty values, and keeps the raw stored id as Native does. Exclude Ctrl-V-quoted input and apply the same rule to both sides.

Received characters keep the original char/mask in Key::received_character, separate from Ex from_character. Existing Control/Alt-only types and Modified with the same mask share mapping identity only. After mapping fails, merge using pinned Linux Native's Ctrl range and Meta/Alt folding into ASCII, without first using Shift to uppercase. Report width changes from merging to Root through typed events. Skip the conversion on that pass for timeout, reports, and confirmation.

The two outstanding regressions for Ex raw definition conversion and premature simplification of received characters are fixed. Raw prefix priority before completion, generated termcodes, and generated Control/Alt width remain open, along with overall raw mapping and M3. Keep the Visual A mark difference in the 448-case diagnostic. Revisit if another Native input boundary or full state disproves ordering or width. No additional human decision is required.

## Generated character width and pinned Native star notation

Vim 8.2.3995 find_special_key skips the star in <*...> without itself removing FSK_SIMPLIFY. It follows the simplification flag from the replace_termcodes caller. Stop treating name.starts_with('*') in Root as disabling simplification and process both Ex sides like ordinary names. Verify with Native observation that inoremap Q <*C-h> deletes X, plus regression for defined Char8 and actual editing.

While Control/Alt remains a Key, count the 3-byte modifier prefix even for ASCII. Count only character width for Key::Char already simplified at definition time or after receipt. Folding during width calculation changes ins_typebuf capacity when expanding unsimplified keys such as Ctrl-minus, altering how many characters are deleted by the next read or interrupt. Native's 4-byte insertion and 71 versus 65 deletions after 20 expansions establish that width must use the same simplification timing as recording and mapping.

Default movement for Space with remaining Shift/Ctrl follows Native nv_right and branches to word/WORD. Insert Ctrl-L is stored in text and last-insert as an ordinary FF character, and after arrow movement follows the usual insertion undo-start check. Other unimplemented Control behavior stays open. Revisit if another pinned Native source/typebuf boundary disproves this. No additional human decision is required.

## Raw prefix arrival and rechecking termcode candidates (investigating)

In a real PTY with 300ms split input, set <Left>=al and nnoremap a x followed by just a edits to bcdef in Native, while Root holds abcdef. The same difference occurs with a local mapping. Final save and screen match after the sequence completes, so this issue requires partial-input observations.

When a→x and az→x coexist, al becomes Left→2x in Native. When the common prefix before the longer mapping's mismatch is at least as long as the shorter complete match, handle_mapping checks termcodes first. Add that comparison for completed InputQueue candidates and correct the earlier claim of unconditional complete-mapping priority. Skip early conversion on the timeout pass.

Avoid a separate Root probe releasing only short exact matches to fix partial arrival. Mapping wait/timeout and ttimeoutlen, concatenation of prefixes already in Engine with code prefixes remaining in Root, local/nowait, and partial raw consumption need common ownership. Duplicating mapping checks in Root would split these rules.

The next design extends InputQueue termcode candidates to Pending/Complete and sends Root's held bytes early with a token. Append continuation bytes to the same segment and update its candidate only when a code completes. When mapping consumes raw, return the token and consumed width to Root via InputBufferEvent so the decoder drops the corresponding prefix. Use the Engine timer for mapping waits and Root timer for termcode waits after mapping failure, avoiding double waits. Exclude bytes already moved to Engine from native_pending_len so typeahead is counted once. Verify macro recording, partial consumption, confirmation and ACK, and incomplete UTF8 under the ownership change. This proposal remains unimplemented pending all input requirements.

### Pending input API and remaining integration

Core TerminalFragment accepts additional raw input and candidate state for the same token. Pending stops literal consumption after failed mapping. Consumption notifications include a count and Root tracks correspondence to actual byte spans. TUI can redecode the remainder after dropping consumed prefixes. These preparatory APIs leave early Root delivery unfixed and retain the preliminary red case.

Redecoding can yield multiple candidates. TUI verified a case where raw map consumes the a of abcd and bc splits into literal b and incomplete c of a separate cx candidate. Avoid sending a single Complete from Root to replace the whole remainder with one key. Reconstruct the unconsumed raw span in Core into multiple units and preserve byte/key-to-token correspondence before connecting Root. For invalid bytes, avoid inferring original byte length from a char's UTF8 length. This boundary, duplicate typeahead counts, and wait-timer ownership remain for the next implementation step.

### Validate reconstruction and wait for reparsing

When replacing an unconsumed Core token with multiple pieces, first verify equality to the original raw key sequence and uniqueness of IDs, then apply atomically. Avoid reinserting consumed raw as new input or reissuing SplitTerminal and double-counting width. Reject an invalid piece sequence while preserving the queue.

After partial raw consumption, invalidate the old code candidate and also pause mapping the rest until the decoder reparses it. Distinguish this from Pending where a code is already known to be Partial, and resume only on Root reparse or candidate update. A pending code also gets termcode wait priority when a longer mismatch prefix is at least as long as a shorter complete match.

Split Root's original bytes by actual consumed length returned by the decoder. Re-encoding characters to UTF8 cannot recover overlong or invalid input bytes. The retention path is in place, with early Root delivery, consumption-notification application, rollback across multiple tokens, and width/timer ownership still unconnected.


### Root integration and returning input ownership for ACK

Connect TerminalBridge to Main key/refresh. refresh applies settings before aggregating TerminalConsumed by token. Sequentially reparsing multiple notifications for the same token discards the old ID too early, so sum all consumed counts first. Reconstruction matches consecutive terminal segments with additional raw input and never moves across a nonterminal segment. Keep ordinary virtual keys without raw input out of terminal tokens.

Pause Root's termcode deadline while Core waits for mappings. Also defer expiry while a reparse event awaits delivery. Subtract delivered raw width from Root pending width and count previously delivered raw only once during reparse. After partial consumption, Root redecodes the remaining original bytes and discards stale complete or incomplete candidates.

Shell ACK reads Root raw input, so recover the unconsumed terminal suffix owned by Core before it reads. Take out tagged Core segments, clear mapping waits, subtract the same number from delivered typeahead without shifting offsets, and reinsert the Root-held bytes. After only a in abcd maps to :!true, bc goes to the ACK response and subsequent normal input exactly once. Full interaction between generated mapping right-hand sides and ACK remains outside this verification.

### Visual entry and screen boundary for shell echo

If v and d finish before one redraw, View never observes a Visual frame. Update the command-line redraw generation on entry so the old Normal message cache cannot return in the next Normal frame. A preliminary View red test showed that clearing the logical message alone is insufficient.

Emit :! echo on the command line while on the alternate screen, return to the regular screen, then output the newline. Matching Native do_bang/do_shell order keeps :!true off the external command output and ACK prompt screen. Compare direct input and mapping launches in real PTY. Revisit for commands with output, resize, or ACK crossing generated input or nonterminal segments.


## Generated input and external shell ACK (in progress after ac349e0)

Native wait_return calls safe_vgetc under no_mapping and reinserts keys other than newline, space, and Ctrl-C with ins_char_typebuf, preserving original KeyTyped/KeyNoremap/cmd_silent. Replaying generated keys as virtual Typed input in Root would alter remap, recording, and width. Classify ACK in the Core generated queue, retaining replayed keys in place with their source/remap/silent intact, and advancing width through existing Consume notifications for consumed responses. As in existing message ACK, skip scroll keys for old messages and wait for another key. Do not take subsequent keys across an action barrier, and use the existing path to return physical terminal input. Continue verifying shell output scrollback and interactions with special keys and all input sources separately.

This is T2 work for the Core queue and Root ACK. Acceptance requires Native parity for intermediate and final full screens and independent saves with x, newline, or space after a :!true mapping RHS, remap behavior, and waiting through scroll keys, plus unit checks of notifications and queue order. The overall M3/M4/M5, final clone, performance, and fuzz requirements remain. No user decision is pending.


The preliminary Up/PageUp red cases reproduced with generated and physical input. Consolidate Consume/Ignore/Replay in a shared Key classifier for Core generated input, Root physical input, and the old standalone reader. Default bkug/Up/PageUp are Ignore, newline/space/Ctrl-C are Consume, and Escape and similar keys are Replay. In 16 permanent PTY cases retaining the original 3, the 9 new generated, recording, and remaining-byte cases matched, as did 2 special and 2 physical cases. The standalone API alone lacks direct PTY verification, but its wiring to the shared classifier was inspected and checked by all-target build/clippy/test. Long shell output scrollback, more interactions, and all input sources for unconsumed action barriers and generated termcode reparsing remain open.


## Quoted substitution delimiters and search pattern slots (in progress after 395784c)

Native :s\/replacement/ and :s\?replacement? use the actual search slot (RE_SEARCH), while :s\&replacement& uses the substitution slot (RE_SUBST). The r flag overrides the choice with the last-used slot (RE_LAST). Existing Engine search_pattern is the last-used value visible in @/ and differs from the preceding actual search slot. Simply stripping the leading backslash and treating the input as a normal pattern would lose both slot selection and bar boundaries.

Wire the lexer, Ex execution, and Core history as T2. Keep the actual search slot in Editor and update it through setting a search, empty search, n/N, addresses, and global, separately from updating the last-used value for substitution. Add an invocation-only search-slot selection to SubstituteOptions and exclude it from stored flags like use_last_pattern. Prioritize r and keep \& reusing the existing substitution slot. In this syntax the lexer starts with replacement because there is no pattern field, protecting bars and comments through the closing delimiter.

Acceptance requires Native parity for text/@/, full states, and bytes for all 3 forms, plus a new corpus crossing r, history, empty search, following bar, quoting, and undo. Reverify the original 963/126/480 substitution groups in full. Overall Vim parity, Native UB10, M3/M4/M5, final CI, performance, and fuzz remain open. No user question is pending.


### Display and input sources for generic global print

Ordinary interactive global print sends the snapshot at display start and the output sequence including the command line to existing HistoryOutput without overwriting individual lines. The first More at 80×24 contains 1 command line and 22 data lines. Keep the short single-line message API, with separate visible output sequence and ACK. Distinguish error/read/readonly with printed_output and retain existing ACK ownership. Keep existing full-row newlines for normal print via print_newlines and explicit blank lines for existing output after read.

Match msg_scroll=FALSE in Native save_current_state by routing ordinary print inside :normal to the existing non-scrolling report, without creating a generic sequence. Ordinary interactive input retains ACK even with subsequent edits. Remove the attempt to skip ACK based solely on the buffer version at print time, which interactive Native disproved. Do not consume text restoration after More/ACK during command input, and clear completed echo on completion. These basic conditions leave long commands, resize, signals, and combinations of all generated input and mixed I/O open.


### Pin differential verification to upstream 8.2.3995 from the Dockerfile

The Ubuntu-patched version rejects substitution counts at or above INT_MAX with E1510. The SHA-pinned Dockerfile source and 2 independently built upstream 3995 executables instead cap 2147483647/2147483648 at EOF and perform substitution. Treating both as the same oracle from the 8.2 version prefix would add an incorrect count limit to behavior that already matches the reference.

Discard the candidate isize limit and INT_MAX rejection. Keep the original implementation and require matching Included patches: 1-3995 plus 4 saved-byte controls at the start of CI. Put the same version as the Dockerfile on local PATH, with no automatic fallback to other patches. check-vim-reference records executable version/SHA and save results. Preserve existing Ubuntu successes as evidence for that executable, with upstream reruns tracked separately.

Archive the incorrect large-count unit and observer and all failure evidence. Pin the reference version's defined 32-bit boundary with new substitution and undo unit tests, and confirm their protection with a preliminary red that temporarily introduced INT_MAX rejection. Keep all 112 original inputs in probe-substitute-counts.py as a diagnostic reporting full-state or original-file differences with a nonzero exit. Preserve the hypothesis-based independent expectations as history because they used an incompatible version, and replace them with an oracle based on actual Native observations. Avoid emulating undefined large-long addition outcomes. Unresolved diagnostic differences, Native UB10, and overall M3 remain open.

Revisit on explicit instruction to change the reference version, a counterexample due to differences in pinned source and configuration, or deterministic verification of undefined input. This corrects the oracle to follow the existing Dockerfile and design and requires no approval for a reference change.


### Preserve virtual end of line after canceling confirmation in upstream 3995

After adding reference preflight, 480 upstream comparisons found 24 differences in cursor immediately after completion and previous-position mark after undo. Separate timer observations for q/Escape/Ctrl-C and q after y also leave the cursor at virtual EOL in Normal mode. Remove the finish_substitute clamp from 72ee9df because it matched Ubuntu's patched version and differs from the reference. Preserve the first nonblank adjustment for global print, read/ACK display, and other ordinary motions.

Correct the 2 existing unit tests to observed upstream positions while keeping their inputs and check counts. Confirm that before the change they fail on cursor position with text intact. The corrected oracle is based on 2 upstream executables, independent timer observations, and the original 480 states. Keep the candidate source/runtime and original 24 failures, and reverify all 480 with unchanged inputs, fields, and deadlines. This supersedes the earlier Normal correction based on Ubuntu timing. Revisit on explicit instruction to change reference versions or counterexamples in command continuation, undo, or real Main.

Adding 4 real Main cases uncovered a missing Ctrl-C footer. cancel_substitute_confirmation cleared the message in finish and emitted no diagnostic. Setting only Interrupted matched the text but moved the cursor to the bottom, so use existing report_text_cursor_message. Verify separate preliminary unit failures for typed text/position and diagnostic, and for the text-cursor retention flag, followed by passes after each fix. Make report ownership explicit in Engine without string special cases in View.


### Pass more as a shared condition for output and ACK

In upstream 3995 wait_return, when p_more is false, bkug/Up/PageUp return to ordinary input rather than being skipped. The current Key classification assumed default more, which was unregistered. Register more as a Global Bool defaulting to true and apply it in Editor classification. Root physical ACK and Core generated ACK use the same Editor classifier. Keep the stateless standalone Key/reader API's default-true contract.

Changing ACK alone would leave ordinary output stopping at More under nomore. Pass paging into HistoryOutput construction so nomore displays all lines and proceeds to ACK. Connect existing streaming/journal, with long global output starting according to display row count regardless of More. Apply changes to existing output and keep nomore after resize. ACK with More disabled also replays back/down responses instead of suppressing them. Keep Core source/remap/silent and consumption notifications.

Verify more/nomore settings, queries, inversion, and reset, paging for ordinary output/global print/read/history, physical and generated ACK, resize, and subsequent editing and saving. Changes to all defaults under compatible and scrollback of direct external child output remain separate work. Keep Key's default classification API and add a stateful Editor classifier and internal HistoryOutput bool. No questions are pending. Use upstream Native 3995 and the existing output structure as evidence.

- After more/nomore ACK, require body viewport preparation before handing ordinary keys to existing ContinueInput. Apply Root's existing prepare_interactive contract to ex-driver without Engine→View dependency or new Effect. Keep the existing : / ? command-prefix path according to Native skip-redraw. Delaying only paint would leave Ctrl-D and similar operations using a stale viewport. &vi restores Native default nomore, and & and &vim restore more.

### Arrow and Page keys at More

Follow pinned upstream message.c do_more_prompt/wait_return by mapping Up/Down to k/j and kP/kN to b/SPACE. Suppress Down/kN as forward keys at the end of long output too. Connect existing HistoryOutput key matching without a new input class or dedicated Effect. Under nomore, replay as ordinary operations through existing paging conditions. All 5 long readonly nomore read cases already matched, so keep warning and viewport handling unchanged.

### Long external child output and scrollback

Pinned Vim call_shell passes child stdio to the terminal and places the message position on the last line on return. Its contract has no internal HistoryOutput-like capture of child rows. For seq 1 60, all 18 combinations of more/nomore, typed/map/noremap, and b/k/Up matched full frames/cursor, saves, and TTY with the existing ACK classification. Keep direct child output and existing scrollback handling for long output. Reverify with 36 short/long conditions retaining the original 18. Limit the result to the observed commands and inputs/terminals, and investigate Native counterexamples if found.

### Ex commands for Select-mode mapping data

Keep the existing design of retaining Select-mode data without transitioning into the Select editing UI. Wire smap/snoremap/sunmap/smapclear into ordinary per-mode mapping execution without a dedicated store or UI mode. Use upstream abbreviations smap/snor/sunm/smapc, avoiding conflicts with smagic/snomagic and similar commands. Compare effective definitions in 6 modes, buffer precedence, remap/script, and errors against maparg using ASCII fixtures. Reverify existing full-state/PTY behavior as a separate contract.

### Mapping listing columns, lookup order, and display ownership

Use pinned map.c:showmap/MAP_HASH and message.c:str2special/msg_outtrans_special as the reference. Core returns MappingListing from the existing trie/order while preserving input resolution order and store. Ex formats mode/LHS/flags. A short single line uses report_text_cursor_message, and multiple or long lines share existing HistoryOutput full-width newline rules. Use existing defer_paged_ex to own following bar commands, without new paging state or Effect. For Native redir, remove only the leading newline and retain original output without normalizing whitespace or line order. The new observer reads actual published HistoryOutput unwrapped rows so multiple lines cannot be missed by observing only the message.

- Additional C1 observations showed that raw mapping msg_puts preserves input cells and translated termcode reports substitute blanks. New report_raw_text_cursor_message owns TextCursorMessage and echo together, while existing report_text_cursor_message retains its display rules. HistoryOutput separates the raw journal from the 2 display cells and keeps the required echo in its first line. Applying raw retention to all reports failed against 2 termcode cases, so reject it and reverify with all 15 original inputs.

### Logical capture for set queries and line output during input (from 0b1fe75)

- Preserve the message string observed by direct execute_ex and add an API to report explicit rows. Publish multiline or over-width reports to HistoryOutput only when an input Ex command completes. Use actual values and shared output rather than guessing contents or introducing observer-specific branches.
- Following pinned Native and option.c, More-q still applies remaining word updates in the same set and cancels only following bar commands. Reject the initial idea of a continuation task per word based on that observation.
- While queries are displayed, scroll previously visible cells. Redraw with updated options after confirmation ends. Preserve the visible body by output identity instead of rolling back number, and revisit with additional Native combinations.

### Ownership of output from bar-chained set queries (from 9f36579)

- Executor retains query rows across synchronous set commands. Use std::mem::take to transfer ownership to the existing pending request only when environment expansion is required. When continuing More, carry over the visible set output's raw_lines and use existing replace_raw to update already displayed rows. Add no separate pager or word task.
- Share row conversion between initial and continuation display. The new Engine regression verifies identical existing Tab escaping and newline splitting across continuation. Arbitrary control-character display parity with Native remains outside that evidence.

### Control characters and nonstandard UTF8 in option queries (from 41724cc)

- Keep original option bytes in OsString and apply Native transchar rules only to queries. Distinguish C0/DEL caret notation, LF as ^@, Mac CR as ^J, invalid standalone bytes as <xx>, C1 as <xx>, the existing nonprinting Unicode table, and spacing for leading combining marks versus subsequent clusters. Observe the values parsed by pinned Vim instead of replacing all overlong UTF8 and surrogates with a standard decoder.
- MessageLine byte ownership resolved the initial 15 diagnostic differences for raw 0x110000 output. Preserve the original 5388 and expand to 5523. Register in CI after bytes, success/failure, and complete text match. Raw9 through real SHELL also verifies display projection. Keep the intermediate JSON/trace and failing source as unresolved evidence, without counting the 15 cases as passes by exclusion or marking them intentional differences. Arbitrary length/ambiwidth/resize/other TERM and all raw input remain open.

### Owned query message values (remaining 15+1 string option differences)

- Give MessageLine original bytes, logical UTF8 projection, and a display string. Pass the same value through Ex rows, pending environment expansion, TextCursorMessage, and HistoryOutput. Connect the query byte API and View display input to their respective projections. Use an adapter of the same value for existing String reports, with no separate observer-only data.
- The original hypothesis would be disproved if identical logical strings showed no display difference. Native msg_outtrans and raw output distinguished Main's leading-combining case from a value with an original blank. Adding a space only to String would contradict the original redir output, so keep display information in the value.
- Implement the owning type and asynchronous continuation, then single- and multiline display, existing API regression, and all original 5388/31 conditions. Root decoding for out-of-range UTF8 and arbitrary length/ambiwidth/resize/other TERM remain unverified paths beyond logical byte parity. Keep corpora and failures under pre-message-final/source/runtime.

- Verification after adoption covered 5523 values/queries, Main32/Raw9 and old regressions, 2034 Rust tests, 8 standard gates, and audit30305. Preserve bytes/display for all 30 lines after More too. Generic reports, Ex errors, and asynchronous errors with the same UTF8 projection do not reuse prior byte/display ownership. Distinguish hex translation of leading nonprinting combining characters from padding for printable standalone marks.

### HOME metadata for queries on expandable options (2026-11-12)

- Match `shell` queries to pinned Vim `option_value2string`/`home_replace(..., FALSE)`. Leave the stored value intact, remove leading space/tab, and shorten real and environment HOME at the beginning of each space/comma-delimited item. Tab is neither a home-shortening boundary nor a delimiter.
- Canonicalize HOME in Root and pass it to Editor separately from the original HOME. Engine/Ex use only the path bytes supplied and read no environment or filesystem state. Existing file read reports continue using the original HOME. Try real HOME first, and convert within NameBuff's 4095-byte limit before rendering control characters.
- Verified real HOME, symlink, relative, trailing slash, empty, unset, nonexistent, root, and separators in 108 Native cases. Revisit metadata when supporting special HOME values starting with `~` or runtime environment changes, and verify Native `:p` handling and cached versus current values. Overall set remains open, and this behavior follows Native.

### Query and diagnostic output on set failure (2026-11-12)

- On `:set` failure, preserve preceding settings and queries, report the Native diagnostic once with the failing argument and remaining separator whitespace, and stop subsequent settings/bar. Return the combined result in Ex's Err projection as well, preserving MessageLine's original bytes and display through Engine failure processing.
- Errors after a bar and queries for unset termcodes append a newline to redir without adding a blank line in the real terminal. Keep the extra newline in MessageLine.bytes and actual rendering in display. Distinguish continuation into the same set after asynchronous option expansion from a bar boundary. Errors from finish_option_expansion activate the same output screen as synchronous Ex.
- Retain complete file/line diagnostics from script silent! execution in the original 14 observations. Permanent differential tests keep original catch v:exception and Native raw JSON, echo the diagnostic text within catch, and compare queries and all diagnostic bytes. Independently verify the real Main diagnostic screen without file/line in PTY. Preserve diagnostic text and the existing corpus in full.

### Restoration target for option< and Native observation mode (2026-11-12)

- For declared options, `<` copies the current Global value to the specified target. Distinguish it from `&` defaults and use existing OptionTarget and typed values. Bool no/inv prefixes do not invert a restored value, while prefixes for other types or invalid suffixes are rejected with Native E474/E488.
- Since setlocal/setglobal already work for binary/report and similar options, correct the old design sentence stating those entry points were missing. Full M4 buffer/window management remains open.
- Native Ex mode enables silent_mode even with non-TTY stdin and adds LF when do_set completes. Switching to `:silent` or -e alone does not remove it. Collect all bytes for new restore queries in Normal mode using -S/--not-a-term and verify with real PTY chained scoped queries. Preserve all 72 original -es/-e inputs, Native values, exceptions, output, and 24 byte differences as separate observations. Keep observer-derived output out of Rust interactive display and revisit it as a separate contract if adding Rust Ex batch mode.

### MVP bang rejection and address domains (2026-11-12)

- Map Native ex_cmds.h EX_BANG/EX_RANGE to CommandDef permissions and reject forbidden bang before invoking the handler. Preserve allowed g!, normal!, generic map!, and similar forms, and reject vglobal! and mode-specific mapping!. Adding :silent itself is outside the MVP table.
- Separate range syntax evaluation from boundary validation. Evaluate numbers and semicolons, but check negative final values and beyond-end addresses after bang rejection. ADDR_NONE returns E481 without evaluating searches or marks, and undo ADDR_OTHER similarly returns E16. For line addresses, failed searches and unset marks return E486/E20 first. Keep ordinary range resolution rules.
- Search-wrap bytes remain in redir, while the terminal overwrites them with the final error line on failure. Preserve the record in MessageLine bytes and project only the final line to display. Keep preceding set queries on separate lines.
- Preserve all output from the initial 380, including sourcing append_command and cwd differences, as separate observations. Permanent comparisons use the existing timer observer's optional capture_messages with physical keystrokes. Root uses the same cwd, real files, and keys. Compare all bytes, 43 registers, 71 marks, and other fields, including % and full diagnostics. Preserve the observer's false default.

### Precedence of NoRange without bang and file option failures (2026-11-12)

- Reject CommandDef NoRange with E481 whether or not bang is present, ahead of file options and handlers. For domains without search/mark, skip lookup and retain earlier number/semicolon effects. Preserve preceding query and diagnostic bytes and display through the shared report helper.
- ++ parsing is pure, so keep the existing I/O path for valid values. Defer a parse error until after read/write/wq address evaluation, boundaries, and search/mark errors. Report E474 only if those checks pass, with no I/O request or partial application of ++bin or similar settings.
- On this failure path, use the existing signed resolver to read all addresses before checking bounds. Later search E486 or mark E20 precedes an intermediate 99. For 99;, clamp the cursor to the active buffer's last line before lookup. Keep the original 8 counterexamples and 8 additional cases after 1190 passes, leaving ordinary unsigned range resolution unchanged.


### Ex save preflight and low-level conversion order (2026-11-13)

- Native do_write checks existing copy targets and directories before buf_write, so put preflight_file_write at the Root Ex entry point shared by Main and ex-driver. Changing low-level save_file/with_hook order conflicted with existing precedence for unrepresentable conversion E213, so leave low-level copy and metadata protection after conversion as well.
- Distinguish canonical E13/E17/E502/E212 as typed io error payloads within Root. Avoid bulk migration of public IoError or error-string parsing and file checks in Core. Preserve injected errors, rollback, and existing metadata mismatch handling.
- Keep the starting name bytes and screen rows once using existing FileWriteInitialized and request ID. Success reports replace them, and failures continue them. Match Native do_cmdline timing for saving ':' by distinguishing the value before asynchronous questions from the executing command.
- Verified original 29 plus 29 separate fixture cases and existing 81, 27 UI plus existing 30 PTY, 2102 Rust tests, and all 8 gates. Revisit the entry point and stage mapping for new save entry points or observed precedence changes in other save stages, codecs, or special files. No human decision is requested.

### Display conversion metadata on save completion

Add optional WriteReport to SavedMeta and pass finalized conversion results and display byte count from Root to Core. Native reports internal byte count with physical newlines and output BOM instead of converted stat length. Keep actual file length separate from the displayed count. None is the fallback for an existing fake backend or recovery without extra information. Preserve strict regular-file encoding and existing target protection and keep all differences from Native lossy and partial writes for independent evaluation. Add no new intentional differences. Revisit if observed reports for more codecs or special files need additional metadata.

### Own command-line quoting state in Core

Ctrl-V Tab vanished from colon history because Ctrl-V did not establish a wait and ordinary Tab was ignored. Add a one-key quote wait to Editor and insert the subsequent character literally at the existing mapping/interrupt policy boundary. Keep quote state in one place and distinguish quoted Ctrl-C from explicit interruption with existing physical_ctrl_c_interrupts. Insert ^ only for display, keeping it out of text and history. Ordinary Tab completion and numeric quoting remain outside verification. Revisit if Native verification of numeric quoting or special keys requires more than a single bool.

### Ex completion boundaries and the Big reference candidate tables

Avoid a special case that inserts ! only in an empty command field. ExHandler returns pure completion descriptions while Core owns replacement range, cursor, and candidate cycling. Reuse the existing range/bar/substitution parser and keep command replay and I/O out of completion. Candidate tables define a name namespace separate from support for executing commands outside the MVP.

Observed option candidate counts and order differ between Normal and Big, so use the Docker and design 840 Big/X11 build for name completion. Keep Docker on Big. Built a separate Big from pinned upstream sources, retained the Normal executable and original observations, and confirmed command589 parity and option359/boolean121. Existing Normal comparisons and feature-dependent option screens remain distinct from Big results. Revisit when the reference Vim version/feature set changes or dynamic user commands join name completion.

### Interactively acknowledged shell results

A shell command after a range write was overwritten by the save report because kept-message redisplay was finalized before output ownership could pass to the later request. Transfer ownership to RunShell and retain echo/status. Identify only completions actually acknowledged in Root with neutral ShellDoneAcknowledged. Prevent duplicate footers while keeping headless ShellDone's existing message contract, without inferring terminal acknowledgment in Core. Revisit if acknowledgment ownership is unified across other interactive external effects.

### Separate original command-line bytes from pasted character values

Converting candidates alone to ByteText would still lose the distinction between original FF and literal ÿ if command line, history, and colon retained String. Use existing ByteText for all three. Avoid a duplicate String and position set or lossy conversion. Keep the observation str API and add an explicit ByteText handler entry point. Reject raw input where the implementation cannot handle it instead of silently converting to str. Verify raw bytes through implemented rv-ex option arguments and continuations, plus 56 terminal conditions, before enabling raw current-value candidates. Other unsupported arguments and full input-origin coverage remain open.

Native observations for ordinary CtrlR register paste showed original FF→C3BF and C0AF→2F, so its rule differs from raw-preserving completion. Keep the original register and convert to character values only on command-line insertion. Preliminary observations disproved the hypothesis that register paste also preserves bytes. Revisit with Native observations for literal CtrlR, all input origins, or additional noncanonical sequences when expanding the entry-point contract. Add no new intentional differences.

### Rendering segments for combining marks immediately after invalid bytes

- Split invalid-byte conversion spans from ByteText and calculate display advance and command cursor separately. Preserve original bytes and combining marks and reproduce Native's initial redraw.
- Based on Big/X11 Vim 8.2.3995 ex_getln.c/message.c/screen.c/mbyte.c and 17 observations around a one-shot timer. On the first redraw for FF+acute, acute attaches to the > in <ff> and the cursor is at 14. Following Y disappears on clearing the end, leaving cursor 15. Ordinary UTF-8 and overlong / do not split this way. Preserve the old repeated acute with a 20ms timer as an observation boundary.
- Revisit when combinations of repeated timers, mid-line editing, silent, or wrapping require different rules. The first 17 alone were insufficient for acceptance. Integration was checked separately through 56 later terminal conditions. Evidence is in /tmp/rust-vim-raw-composing-e465f24.

### Logical cache and physical cursor for raw completion

- Separate logical cells, cache cursor, and physical cursor in NativeScreen, sharing transient ... and partial redraw support for completion. Avoid correcting only final columns or adding a list dedicated to replaying combining marks.
- Based on pinned Native screen.c/mbyte.c and 10 independent reference cases. 5/6-byte units do not advance physically, and ambiguous width and emoji invalidate the cache. Clear skips logical blanks and moves the terminal unconditionally while invalidating the cache. All phases, original files, saves, exit, and TTY matched across the original 42 and additions totaling 56 (55 unique).
- Native initial-value escaping caused the SHELL whitespace difference, so align Root initialization. Reject adding 3 backslashes to every candidate. Preserve spaces after combining marks in query display only and keep report bytes.
- Revisit if other TERM, widths, attributes, silent, or input origins reveal a different cache contract. Parent completion remains open and no new intentional differences are added. Evidence is in /tmp/rust-vim-raw-completion-8df3f5a.

### Input termcode completion and Ex syntax unquoting

- Look up current input termcode values in the existing terminal key table and use them as ByteText candidates. Pass original bytes to execution too. Share ordinary option escaping while using termcode-specific unquoting for storage.
- Based on Big Vim 8.2.3995 option.c6200-6370/6570-6688, full states for 12 Native reference cases and 3 raw cases, and 36 real PTY cases. The 2 bar/quote differences in the original 18 came from missing Ex syntax consumption of one backslash before option processing, rather than candidate escaping.
- Only set-family commands use the immediate preceding backslash for Ex bar/quote/newline boundaries. Keep CtrlV consumption separate from ordinary option word splitting. Pin 70 Native-only cases for slash counts 0–5, each delimiter, and 2 value types. After environment expansion, reparse continuations from the original input offset. Reducing candidate escaping conditionally would hide discrepancies in stored values and other callers.
- Revisit when expanding to output capabilities, wildchar/pastetoggle, unimplemented options, other profiles, or additional input origins. Add no intentional differences or items awaiting human verification. Evidence is in /tmp/rust-vim-term-completion-f611169. The combined 379 states and 365 terminal conditions, protection24/marker7, 1122 queries, and audit24254 passed.

### Ownership of diagnostics and literal input during completion

- Add LiteralWithDiagnostic to the pure Ex callback so Core displays the diagnostic and returns the same trigger to ordinary input. command_completion_output owns visible completion diagnostics separately from history_output, which takes Enter/More input. View reuses existing HistoryOutput layout from both static render and stateful Renderer.
- Based on pinned Native cmdexpand.c236/c2091 and 3 regex-boundary cases. A reversed range leaves both E944 and Tab, and command input continues. Consuming it as Unavailable or creating ordinary ACK waiting would differ. The preliminary Ex unit and stateful View unit each failed before implementation and passed after the fix. All phases, source, save, exit, and TTY also matched in 3 pinned regex-fixed real Main/Native pairs.
- Revisit if long/raw prefixes, repeated diagnostics, resize, pager, or additional input origins require generalizing output ownership. Keep those in UNVERIFIED markers, with the parent still open and no intentional differences. Evidence is in /tmp/rust-vim-mapping-completion-13f07b8. The latest full gates, 38 PTY cases, and all old regressions after the fix are still required.

### Variable evaluation and modifier boundaries in filename completion

- Ex resolves the leading variable without I/O and gives the request ownership of original-byte value, consumed position, unnamed state, and modifier eligibility. Root reuses existing filename modifiers on the post-addstar pattern and resolves only path operations with request-time cwd/HOME and a deadline-bound callback. Share existing string substitution through a pure entry point taking explicit case settings, and use the existing Editor wrapper for ordinary Ex execution.
- Pinned Native filepath.c expand_wildcards_eval evaluates only the leading variable after addstar. Globs in values become active during enumeration, and failed variable evaluation falls back to the original pattern. Native's 196 conditions capture relative/special/raw/unnamed forms, buffer numbers, cursor tokens, modifier order, substitution, and diagnostic suppression. All Root candidate bytes matched when given the owned descriptor. Verify Ex resolution from actual input and setting snapshots in 3 separate tests. Distinguish cases where descriptor acquisition remains unconnected, such as source variables.
- Shorten HOME only when the original pattern starts with ~/, skipping ~ inserted by %:~. If the original starts with backslash plus tilde, quote candidates the same way. Four Native-only physical-input cases and 14 Native API cases confirmed the distinction between HOME and $HOME and that quoted ~ stays literal while traversing directories on the next Tab. Keep environment HOME and verify with Root-owned values and a temporary fixture.
- Revisit if active source/argument-list/oldfiles, dynamic character classes, or remaining quote/context/pending observations require broader descriptors or failure handling. Keep these in UNVERIFIED markers. Count candidate APIs and Native-only terminal checks separately from Main pairs. Overall completion and M3 remain open. Evidence is in /tmp/rust-vim-filename-completion-df7f669.


### wildignore evaluation order and literal/raw comparisons

- Match ignore patterns with existing rv-regex using Native file_pat_to_reg_pat, compiling later patterns only when needed for a candidate. Share only cached compilation results and preserve original-byte names and full/short/tail selection.
- In 594 Native cases, malformed later patterns produced no diagnostic if there were no candidates or an earlier * had excluded them, and returned E219/E220/E944/E54/E55 otherwise. Another 25 confirmed literal interpretation of unknown POSIX names and the Native diagnostic for extra closing brackets. Preserve the 337 differences from glob-only matching in the original log and all 112 actual Native exceptions in fixtures.
- Compare literal paths by original bytes and use Native characters for wildcard and case-insensitive components and sorting. In 14 additional conditions, raw FF and Unicode ÿ were distinct literal names but matched as the same wildcard character. Preserve candidate name bytes and the old public raw distinction test. Keep old inputs for unknown POSIX names and correct Invalid expectations to valid as in Native.
- Revisit if additional non-scalar or control-byte regular expressions, dynamic fileignorecase or character classes, remaining glob contexts, or terminal diagnostics reveal further requirements. Keep them unverified and retain Main/Native28, full regressions, and final audit requirements. Add no intentional differences or items awaiting human verification. Evidence is in /tmp/rust-vim-filename-completion-df7f669.


### Candidate API exceptions and interactive completion diagnostics

- Return candidates and diagnostics together from Root's detailed result, and pass them from app/ex-driver to FilenameCompletionWarned. Preserve the original query wrapper contract of returning the first diagnostic as Err. I/O and cancellation remain hard Err without partial success. After checking ID, original command, and cursor, Core passes diagnostic rows with command... exactly once through existing HistoryOutput ownership and layout, applies candidates, and resumes typeahead without ACK.
- The Main comparison after 2232/8gate still differed on 2 ignore errors after aligning cwd. Native getcompletion throws, while physical Tab emits E220/E944 per candidate and retains candidates. In 5 separate Native cases and all 33 Main/Native cases, conversion failures stopped listing, regex failures continued, diagnostics survived zero candidates, and cycling the cache did not repeat diagnostics. Keep candidate API exceptions distinct from interactive candidate retention.
- Start both children in the same fixture cwd, with existing observer callers retaining None. Preserve the original 28 inputs, all 7 fields, 250ms, and 10-second deadline. Verify all 28 Native results before and after the setup change match. Equal search environments leave :cd unimplemented. Preserve the original failures with 23 and 2 differences, recording their origins.
- Revisit when raw or long prefixes, repeated requests, resize, pager, or other contexts/input sources require broader diagnostic ownership. The latest 2235 Rust tests, 8 gates, and 33 conditions passed. Old full regressions, final audit, commit, and parent completion remain separate requirements. Add no items awaiting human verification or intentional differences. Evidence is in /tmp/rust-vim-filename-completion-df7f669.


### isfname classification and whitespace for ++ options

- Validate isfname as an Editor Global string and use the same pure classification table in Ex. Share the pinned Native UTF8 initial table and existing rv-regex case equivalence without OS, filesystem, or locale reads in Engine/Ex. Evidence comes from 364 setting conditions, 532 context conditions, and 18 Native physical-input conditions. After fixing, all fields in the 18 Main/Native cases matched and full regressions of 413 states and 514 terminal cases plus audit36274 passed.
- Rust ASCII whitespace differs from Native vim_isspace for vertical Tab, so explicitly use 9..13 and space for ++ option boundaries. Preserve Native API12 and real-input6 observations, 4 following differences in the 6 pre-fix Main cases, and the preliminary red/green for all 532. Also keep the original 520/12 conditions and all 508 pre-fix passes as evidence for that executable. Recheck if the Native pin/profile or character table specification changes.


### Reparsing +command and candidate API scope

- Return an unfinished edit +word to the existing Ex completion loop using its original ByteText offset. Use internal Context Command(offset)/Completion and keep the public Engine result type and I/O surface unchanged. Ordinary file commands handle the generic terminator first, reversing order only with +command.
- Pinned Vim8.2 Big skip_cmd_arg skips a backslash and its following character and ends +word at 9..13 or space. EX_CMDARG applies only to edit among MVP file commands. getcompletion cmdline runs once while physical Tab set_cmd_context loops, so empty outer API108 candidates alone cannot establish interactive expectations. Explicit inner candidates/offsets in 45 cases and all fields of 14 physical-input cases matched. Treat a literal Tab after a quoted space as the file boundary on the next Tab and keep quotes or bars inside +word.
- Revisit if other EX_CMDARG commands, unimplemented producers, deeper nesting, or combinations of raw/control/input origins reveal additional requirements. Outer108 does not establish full Main parity. The parent and M3–M5 remain open. Evidence is in /tmp/rust-vim-plus-completion-bbac2b3. Full regressions and acceptance audit are separately required. Add no items awaiting human verification or intentional differences.


### PATH order for shell completion and reuse of pending requests

- Connect the pure ShellFiles descriptor to existing FilenameCompletionContext/Effect and use typed Files/ShellCommand/ShellArgument kinds to choose Root candidate generation and quoting. Share existing command/cursor/ID checks and candidates with diagnostics, without separate shell completion pending state or cancellation IDs.
- In 408×2 pinned Native candidate and diagnostic cases, order within each PATH directory and suffix handling differed from a global sort. Explicit . and empty entries or empty PATH also treated local executables differently. Add 4 diagnostic cases to 20 Native-only inputs and verify that earlier ignore patterns can suppress later syntax diagnostics. All 816 candidate results and 24 actual Renderer screens with 3 follow-up steps matched. Query exceptions do not imply disappearance of physical-input candidates.
- Revisit if more PATH lengths, permission races, or combinations of environment, raw/control input, and quoting need further rules. Root retains I/O, deadlines, and cancellation. Acceptance requires 24 real Main/Native cases, all old regressions, all standard checks, and the final audit. Full shell completion, general wildmode, the completion parent, M3–M5, clone full CI, performance, and fuzz remain open. Evidence is in /tmp/rust-vim-shell-completion-ed700fd.

### Shared environment-name completion requests and UTF-8 reference conditions

- Pass the pure EnvironmentNames span and Environment kind to existing filename pending state and enumerate names only in Root. Keep values outside candidates. Preserve duplicates after truncation to 99 bytes and use Native character decoding, forced-case matching, and environment-name escaping. Path sort keys transform character values and are unsuitable as match units.
- 324 pinned Native conditions and 25 additional distinguishing-byte cases established the span excluding $, names with empty values, non-identifier punctuation, long-name duplicates, and case equivalence of µ with Greek Μ/μ. Preserve the preliminary 28 screen differences, 27 brace candidate differences and 4 following differences, 5 µ differences, and 5 from sort-key misuse. Fix with unchanged expectations. Only incomplete ${NAME completion turns shell failure into empty candidates, so replace the existing silent bool with Strict/Ex/Completion. Keep shell failure handling for execution.
- Limit child environments to dedicated variables and fixed PATH/TERM/LC_ALL=C.UTF-8. The first 2 physical µ differences came from only Native using latin1. Directly check encoding with omitted and explicit locale and retain the failing reference. All 26 physical inputs matched with UTF-8 on both sides. All Native fields for the original 24 ASCII cases stayed the same. Single-call getcompletion candidates and actual input are separate evidence.
- Revisit if isident settings, more raw/control cases, truncated UTF8 boundaries, or other input origins reveal missing behavior. Verified 2250 Rust tests, 8 standard gates, the new 26 and all old regressions (413 states/578 terminal cases), final audit38057/errors=[], and CI integration. The completion parent, M3–M5, latest clone full CI, performance, and fuzz remain open. Evidence is in /tmp/rust-vim-env-completion-2a71f3f.

### Shared grammar and separate classification for isident and isfname

- Add a private entry point to the existing FilenameCharacters parser to choose the initial table, and use the shared parser in a separate IdentifierCharacters type. Preserve isfname's public API and default classification. Connect the global option, set list operations, and completion-time byte classification without I/O or new pending state.
- Observed pinned Native charset.c's shared grammar loop, 368 setting conditions (66 exceptions), and classification of 1..255 and higher characters for each value. Identifier starts all false and remains false at or above 256. Filename starts true at 160..255 and remains true at or above 256, so it requires separate contains rules. An invalid direct let update restores its old value with an empty exception. As in direct isfname validation, compare original input and returned bytes to determine success. Preserve set-family exceptions separately.
- To keep test marker names out of bare $ completion, identify the controlled Rust child with a libtest skip argument. Set explicit dummy VIM/VIMRUNTIME values in Root child to match the names Native creates automatically. Diagnose all 48 differences among the initial 480 as only the 1 marker name and 2 Native names, and preserve original results. Align environments directly and avoid candidate filtering, expectation changes, or unsafe shared environment mutation.
- Revisit if raw/control syntax, additional Native classifications, or other input origins break shared parsing. Propagation to regex classes, environment expansion, and eval, plus the completion parent, M3–M5, latest clone full CI, performance, and fuzz remain open. Verified 2256 Rust tests, 8 standard gates, 14 new and all old regressions (413 states/592 terminal cases), final audit39718/errors=[], and CI integration. Evidence is in /tmp/rust-vim-isident-94de37e.

### Linux long substitution counts and range addition in the pinned reference

- In the original 112 pinned Big 8.2.3995 conditions, overflowing counts saturated to LONG_MAX through atol, and a negative range sum updated search and substitution history without visiting lines. Do not use the INT_MAX rejection specific to the Ubuntu security-patched build.
- Saturate to isize as the Linux long equivalent and define the addition observed in the pinned executable with Rust wrapping_add. C signed overflow has no general guarantee, and uninitialized memory behavior remains outside scope. Keep normal substitute API range checks and use a dedicated entry point only when no lines are visited.
- If the reference executable or target architecture changes, reobserve all 112 original inputs, full state/source, and real terminal diagnostics and saves. Unit and affected crate tests have passed. The latest real driver, real terminal, and full acceptance audit remain in progress.

- Make the remaining 51 substitution diagnostic cases from the original 112 pinned Big real PTY cases permanent for single messages and text cursor. Connect E939/E488/E146/E486, singular/plural count-only forms, and print position to existing text-cursor reporting. Add a substitution wrapper in the same module without increasing the print formatter's visibility. Share the same cause across ordinary and multiline cases, preserving asynchronous confirmation behavior.
- For 3 cases with a substitution error after a success report, transfer only Engine-issued reports from a takeable slot to existing Ex messages and reuse existing multiline/Enter ownership. Comparing message text before and after cannot distinguish identical consecutive reports or stale output from another command. Return the combined message on error and preserve the text-cursor marker through Engine Err handling. Accepted with full parity for the original 112 full-state/real PTY cases, 3003 old states, 14 existing groups and related terminal cases, and final audit89492/errors=[]. Unverified combinations and the M3 parent remain open.

- On 2026-11-14, full CI for clean clone507aaf0 found 2 PTY wait test failures and 66 errors. Explicitly inject the outer diagnostic name and receive→0.02-second pump into extracted tests, and retain assertions for unexpected exit and deadline expiry. Fix the exit race in 11 functions with the same post-poll predicate recheck as existing passing examples. Verified 57 functions and 399 scenarios, the original 201 real PTY cases, and standard2273. When process exit itself is the success condition, wait returns on exit 0/7, while caller checks for exit 0, saves, and TTY stay independent.
- The 4 initial substitution prompt differences from the additional audit are existing product defects outside the wait change. Retain the original audit.py, screens, and red results separately from audit-harness, which verifies only the original contract. Next fix ordinary confirmation questions being in Japanese while startup uses English. The M3 parent and full CI stay open. Arbitrary combinations are not automatically new MVP criteria.

- On 2026-11-14, use the same Native English wording for ordinary substitution confirmation as at startup. Make the previous audit's 4 differences fail first with an exact-text unit test and extra assertions on all frames for the original 4 initial questions. Fix one literal with confirmation state, queue, and undo unchanged. Accepted with the original 480 full states, 145 confirmation saves/readonly30/report180, 2274 Rust tests, 8 standard gates, 8 real runtime groups, and final audit41219/errors=[]. Existing status-line projections for the 145 saves and readonly are narrower than all-24-line comparisons. Arbitrary raw/width/input combinations and the M3 parent remain open.

- On 2026-11-14, full CI for fresh clone fb60515 hit the 5-second pty-load exit timeout. Even after raw setup, about 23KB of unread output blocks the app on stdout, and draining without further input exits normally. Keep the deadline and read PTY output while waiting for exit. Preserve caller exit0/file bytes/termios assertions and finally ownership. The helper keeps timeouts distinct from child exit and returns exit 7 unchanged. Add 3 real-process tests to CI for 1MiB output, silent timeout, and nonzero exit. Accepted with the original 2 codecs, 4 unchanged save cases, 57 waits/399 scenarios, standard2274, and audit605. The app is unchanged and full CI completion remains open.


## Concrete Buffer.apply consolidation signature and internal history selection (revision 2)

Reject the original generic Into<ApplyRequest> because apply(tx.into()) produced E0283 in a minimal compilation example. Preserve the designed apply(Transaction) and add an internal variant to public UndoSave with an opaque token that external callers cannot construct. Keep existing semantics for the 3 values. Exhaustive matches on the public enum need updating, so API compatibility is limited. Treat it as unimplemented until all known workspace builds and actual crate checks for external construction rejection and internal privacy pass. Revisit if a published external consumer is found or actual Core boundary/history/notification/golden checks fail. Keep the original proposal, earlier snapshot, and raw logs from 10 compilation examples in /tmp/rust-vim-buffer-apply-f5c8aec.


## Remove CPU-query I/O from cold regex compilation

On 2026-11-14, traced a cold backreference search using independent regex-driver and actual Editor ex-driver, confirming that fancy-regex→regex-automata's default pool capacity reads `/proc/self/cgroup` and `cpu.max`. Confirmed causality through actual syscalls and the `Config::get_pool_capacity` stack corrected for ELF offset, plus 6 passes unguarded and 1 linear pass and 5 backreference/lookaround/substitution failures under guard.

Retain all 62 original files from the checksum-verified 0.20.0 distribution archive and add `.pool_capacity(1)` to `RaConfig::new()` in `options_to_raconfig`. The public builder lacks a pool setting API, so use a local path patch. The cost is retaining about 1.4MB of the original package and maintaining a diff on update. This single line is the only behavior change. Set the vendor minimum to regex-automata0.4.18, which has the API, and update only that package in the vendor standalone-test lock from 0.4.16 to 0.4.18. Keep Root's resolved 0.4.18 and other lock entries. Retain license/provenance and SHA for each original file in vendor, and preserve other lock entries. Pool cache-line capacity 1 can affect multithreaded contention, so verify search/substitution compatibility and performance.

Root global warm-up adds hidden ordering dependence and cannot guarantee purity for an independent Editor. Removing std from fancy alone leaves the query through feature unification with regex-cursor and similar dependencies. Change the one delegate setting actually used rather than replacing the backend, rewriting patterns, or changing all regex-automata defaults. Unused RegexSet uses a separate config path, so the patch covers only the active path. Revisit when upstream adds a setting API, dependencies update, or RegexSet is adopted. Complete the callback/log/dependency audit for all handles separately and keep the cross-cutting rule open beyond this regression.


## Pinned Native location and detection of a missing reference

On 2026-11-14, the pinned 8.2.3995 Big installation under the old /tmp location disappeared during a long comparison and PATH search fell back to a Debian-patched build. The cause and actor remain unknown. Verify the backed-up binary's SHA d9409827efd0cabea67f21ded8f95a510bdeb00e7096ba646bb5ac99e132d2fe and mode and retain the same bytes in Git-untracked target/reference-vim-8.2.3995-big. Use the same build and version, reject the failed cohort, and reverify all inputs.

Use a PATH launcher that execv's a fixed absolute path and fails with 127 if the reference target is absent. Avoid shell startup changes to PWD/SHLVL and verify argument and environment equivalence in controls. Record launcher and actual Vim digests separately and check both before and after each comparison job. Preserve final-audit read errors as explicit failures of reference invariance, without counting them as successes or leaving audit status stale. Vim itself has no Root changes, and Docker keeps the pinned tag/patch/Big policy.


## Complete build artifact writeback before save fault tests

On 2026-11-14, reproduced an isolated full CI save-stage Timeout in a Rust workspace test with a fresh target. In the actual trace, 4 backup syncs took 4.155202 seconds total, and the 5-second monitor killed the child while fsync of the temporary ready marker was still pending. The save stage had not been reached, so this was not a missing notification. I/O pressure and about 5.5GB of Dirty were also observed, without identifying an external writer.

With the same source1137 and actual test binary, sync only the Cargo artifacts, 3317 files and 584 directories totaling 20,722,844,298 bytes. Then all original 2292 workspace tests passed without recompilation. The longest of 193 traced fsyncs took 0.012962 seconds. Each test still creates its own fixture, and save code, 5-second deadline, 22 conditions, kill/wait, and all byte/link/recovery assertions stay intact.

CI finishes compilation with cargo test --no-run, syncs regular files and directories within Cargo metadata's target_directory, then runs the original cargo test. Use read-only FDs, sync each hard-link inode once, avoid following symlinks, and surface I/O failures. Avoid global sync, fixed sleeps, profile changes, or removal of save-side fsync. The cost is post-build synchronization time and it separates build writeback from monitoring arrival at fault injection. Rediagnose with the same deadline and input if the Cargo target location, file types, or filesystem change, or the delay recurs after preparation.


### Start point for named-input expiry comparisons

Waiting 1.2 seconds after sending a prefix to Native includes time before Native reads it. An independent control confirmed Native was stopped by SIGSTOP, then resumed it 1.05 seconds after sending. It reproduced the same difference as CI, one modified event versus 7 literal events. The original CI trace lacks read timing, so its scheduling cause remains unknown.

Check Linux PTY slave FIONREAD until the unread prefix queue is empty before beginning the original 1.2-second expiry wait. Use existing process-liveness checks and the 10-second limit for read waiting. Preserve the original 88 cases, byte sequences, two-part splits, Native observations, all assertions, and decoder expiry rules. This synchronization alone fixed the forced-delay control, and all original 88 matched. An empty queue does not guarantee parsing has finished internally. If a long pause during parsing recurs, observe its timing and input arrival before rediagnosing.


### Observe the readonly save PTY response before evaluating it

Full CI for 2e26196 failed in the 0644/explicit readonly/forced write case because the query span was empty at the 0.2-second check after sending. All 8 original conditions passed in an isolated run of the same frozen executable, but the original CI has no syscall timestamps and its specific delay remains unknown.

On the same binary, strace delays of 600ms per fsync reproduced the empty-response failure with the original send at 0.3 seconds and evaluation 0.2 seconds later. Keep the send time, then wait for either readonly/noreadonly within the existing 10-second limit. The right noreadonly response arrived after the final fsync, 1.55 seconds after sending, and all 3 fsyncs succeeded. All 8 original conditions passed under the same delay, with identical Native/Root result dictionaries to ordinary execution. This isolates the observation timing defect without establishing that CI had the same fsync delay.

Keep the 0.3-second query send and wait for the actual option-name response independently of the expected Bool. An incorrect readonly still fails the original assertion, exposing violations in handling input during save. Use word boundaries to distinguish the response from `'readonly'` in E45 and path substrings, and use all output from write start through query response to evaluate E45. Keep the 8 inputs, all assertion conditions, readonly expectation, physical bytes/exit/TTY, and existing 10-second limit. Keep save code and the deadline, with no fixed sleep or retry added.


### Exclude the command-entry overlay from message backgrounds

In full CI for c5082c1, an old command line persisted in 5 of the original 13 resize cases at Enter for long set diagnostics. The standalone original executable reproduced the same 5 differences, with matching Native full screens/cursor, source and independent saves, exit, and TTY. On the structured MessageLine path to retains_visible_body, Background stored a Frame containing the preceding command overlay.

After drawing the buffer and screen cache, Renderer stores the pre-overlay Frame as the background. In ordinary operation, it still stores the finished Frame. Skipping capture entirely during input would leave the background uninitialized if the first draw occurs during command entry, losing pre-number text in the existing option-output test.

The new unit test asserts entry to the structured-message path and compares ASCII/wide/combining input with and without a prior render, after shrink, restoration, and Enter. Verified red→green, 26 related tests, 56 screen pairs for the original 13 cases, 7 wrap and 62 option-output cases with all fields/saves/TTY. All 5 Native fields for the original 13 and bytes of 3 scripts stayed the same. Preserve existing observation times and expected screens.

Preflight on the first real terminal verification launch detected that the pinned reference was missing from Root target, and stopped before any comparison. Restore and then compare using the saved Native ELF with identical SHA/mode and the C exec launcher. The cause is unknown, so do not attribute it to Cargo, cleanup, or any other actor without evidence.

### Original shell argument bytes and filename modifier boundaries

Pass original ByteText to shell expansion and preserve literal original bytes when building OsString. Distinguish traversal of ordinary UTF-8 bytes from the widths of internal characters representing original bytes. Keep filename variables, quoting, history expansion, RunShell/RunFilter owning types, and the I/O execution site. read/write accept raw input only when the argument is a shell form after removing valid file options, keeping ordinary filename arguments outside this change.

Use the existing ByteText continuation for I/O waits such as filename :p. If raw bytes occur in syntax actually consumed by a modifier, avoid executing substitutions over proxy characters. Keep raw filename substitution syntax open and outside intentional differences.

Evidence comes from 4 new Ex tests checking request bytes, 6 execution forms, different IDs and duplicate responses, and rejection of unsupported syntax, plus 6 actual shell I/O cases with pinned Big Native and PTY comparisons for completion-derived raw, Unicode, overlong, and marker data. Native also converts directly typed physical FF to Unicode, so generate original-byte terminal regression input by Tab-completing a unique filename. Add 4 cases while preserving all original 17 PTY inputs, assertion conditions, and the 10-second deadline. Revisit for raw filename modifiers or new input origins.

### Preserve original bytes in regular filenames

Ordinary edit/read/write/wq also take original ByteText, extract quoted characters from their original spans, and join them into filenames. Preserve quote positions in internal UTF-8 coordinates for glob/environment expansion and convert back to PathBuf from original bytes. Route filename-variable and modifier results through the same ByteText path without rejecting them via String::from_utf8. Keep request types, I/O execution site, and continuation ID checks.

Additional variable tests showed that %/# register construction also converted bytes to U+FFFD via to_string_lossy. Build Register.text from OsStr bytes without converting filenames to display strings. Preserve bytes for numbered buffer names the same way. Remaining to_string_lossy use is for str matching of buffer names. Overall raw name matching remains open.

Reject raw file options, edit +command, and raw filename modifier search/substitution as separate open items. +command is edit syntax, so generic filename processing still accepts +leading names for write and other commands. Keep pinned Native's actual write! +rawFF save and the preliminary red case. Revisit when connecting these unsupported forms or new input origins.


### Preserve original-byte patterns without converting to canonical String

32 Native conditions confirmed that original width and quoting can alter composing atoms and consumption ranges even for the same character value (baseline cf6b47b). Plan to keep ByteText original positions and widths separate from Native character values and wire them to existing NFA value predicates. Implementation must preserve the combining-mark difference between FF and UTF8ÿ and quoted/unquoted C0 AA. Adding only a type or substituting PUA/U+FFFD is insufficient. Revisit if the upstream pinned reference and original 32 cases stop supporting the distinction. Implementation acceptance remains open.


## Own Native pattern positions separately from character values

In the implementation based on 565916d, PatternSource keeps the mapping between ByteText original byte positions and storage positions and passes NativeCodepoint through literal, class, and range AST nodes. Ordinary UTF8 input without raw origins uses the original str API. Converting original bytes to canonical String would break pinned Native controls for FF versus UTF8ÿ and C0 AA versus ordinary *.

Existing 2-bit masks cannot distinguish exact values and ranges for non-scalar classes, so Atom owns a character-value predicate. Use existing class/casefold for scalars and check values and ranges for non-scalars. Even on ordinary Unicode text, send Native pattern matches through the existing coordinator instead of accepting only the broad internal fancy program. Add no dependency or I/O.

Native observations show that negative lookahead for a noncanonical combining mark attaches to the whole atom, including a dot or a leading literal *. Uppercase decoded from a raw character class also affects smartcase. When restarting hint search after noncanonical NUL, clear both the empty thread list and the epsilon visitation generation. Confirmed start positions with Native searchpos and a new Rust regression. Read quoting and combining widths from original positions, so advance through the source using original widths.

This integrates the library entry point. Engine search history and search addresses, Ex raw plus guard, and the original substitution UB10 remain open. Acceptance requires the fixed 32 conditions, all existing corpora, standard checks and Native comparisons on the latest source, and each 30-minute fuzz run. Revisit if original bytes, range, capture, or syntax binding differ against the same pinned Vim.


## Map unsupported shell input converters to Native's multiline diagnostic

Convert actual conversion failure from an unsupported Named encoder into two lines, E213 with the original input path and E482. A single generic EncodeError did not trigger Native's Enter prompt. Synchronous execution also owns the private temp directory before encoding and shares diagnostic generation with asynchronous preparation. Keep invalid ranges and non-conversion I/O errors on their own paths, and preserve existing interruption warnings and cancellation. Reuse Engine multiline history/ACK without a new ACK state or Effect.

The original 64 PTY cases waited for contiguous raw text, missing the actual ACK even after the product fix because ANSI occurs between cells. Reconstruct the screen with command-screen and match the complete prompt on the cursor row. ACK is on the ordinary screen during shell execution and the editor screen for preparation failure, so use the cursor rather than a fixed row. Keep inputs, 10-second deadlines, child output, saves, original file, exit, and restoration checks for all 64 pairs, and add E213/E482 and ACK parity. The pre-fix binary still failed the new check for missing ACK in the original third condition. Revisit if diagnostics, display, input restoration, or saved results differ against the same pinned Vim.


## ByteText ownership of search state, requests, and saved input

For Engine search integration, use ByteText from search confirmation to compile_text for highlight/preview patterns, previous_pattern, and search input saved for dot. FF-origin patterns and ordinary UTF8 ÿ can have the same storage display with different combining-mark matches. Compare ByteText provenance in cache identity too. Avoid parallel display String and original ByteText fields. Keep str APIs as wrappers and construct ByteText for backward search quote removal from the original source slice.

Normal mode and search dot share existing Native character-value reading. Normal keeps Escape/Enter conversion and dot keeps existing scalar key classification, separately from recorded-macro K_SPECIAL decoding. Real TTY/timer confirmed that Native incsearch getcurpos returns col4 at the end of D800 on a line containing only that character. The preview cursor keeps the existing match-end rule.

The new comparison uses existing ex-driver byte_registers and observe_register_bytes to compare cursor, original bytes, and type in 12 register/Normal input cases. Wire and audit Ex original-byte address slices, diagnostics containing patterns, and other Ex producers such as global/substitute separately. Raw plus guard and the M3 parent remain open at this Engine stage. Revisit if pinned Native search state, display, replay, cancellation, or late arrivals differ.


Added real terminal numeric-quoted searches reproduced a Native display difference in the prompt left by 5/6-byte values. Search cursor and edit/save matched, with display still open. Keep all 5 pairs' assertions and failures. Next fix command_line_echo original-byte append. The original 11 successful groups retain their scope.

## Append numeric-quoted Native character values and track the physical cursor

The added real PTY cases for f379aa9 found that after 5/6-byte search, the retained prompt was Native '/^' versus Root '/�'. Additional Native observations during input showed 110000 as '/�' at cursor 2 and 200000/7fffffff as '/^' at cursor 1. After X, those became '/�X' at cursor 3 and '/X' at cursor 2. For 5/6-byte output, Native's display cache advances even when the terminal cursor does not, so rebuilding from logical position alone gives the wrong display.

Render the literal marker echo with existing NativeScreen, and pass numeric-quoted appends from original ByteText to put_text. Leave the original caret in place before 5/6-byte output and let NativeScreen's physical cursor and cache rules handle it. Use those rules to update cursor after raw append too. Removing String projection alone still left the caret-removal path, and the next fix left additional input with a stale cursor. Tests caught both, so reverify with 8 new pairs including actual Native observations during input. Keep saved bytes and character values independent of terminal display.

Ex original-byte addresses, raw plus, substitution, and M3 overall remain open. Revisit if pinned Native differs in cursor during or after input, remaining cells, subsequent input, or saved bytes.

## Original source for Ex search addresses and resolved diagnostic values

Keep RangeSpec as borrowed str and pass the owning source to the private resolver and all callers. Recover the original pattern slice as ByteText via text_part and use backward normalization and Engine text APIs. Preserve existing rules for resolving numeric addresses, semicolon current line, and numeric ranges passed to Load/filename continuations. Resolve copy/move/t destinations by offsets in the original source too. Allow raw bytes only within parsed search patterns and reject raw marks, command names, and unconnected arguments outside those patterns instead of executing proxy characters.

Build E486 MessageLine from the actual saved search register because backward search unquotes outside character classes and empty patterns reuse prior ones. Convert mismatches to E486 even during quiet lookup before a parse error. Preserve original bytes/display in bare/inherited re-reporting and when assembling earlier messages for a command error. Match the Err string to typed line.text. Follow 6 Native precedence cases by searching before unknown command or bang errors and skipping search when the command disallows a range.

The new 74 comparisons keep the original 50 inputs and add 24 destination cases to verify cursor, search register, saved bytes, and E486 failures. Successful print output and screen acceptance are separate, and their original observations remain. Original-byte print, global/substitute, raw plus, and other producers still need integration. The M3 parent remains open. Revisit if address evaluation order, search state, diagnostic bytes, or saved results after continuations differ from the same pinned Native.

## Capture the raw interrupt boundary after Ctrl-C completes

In the original 12 full-CI conditions, only 8191 compared Native quit help to Root's stale ':set noro' display at post/acknowledged. Current Root also reproduced cleanup :wq being discarded by a pending Ctrl-C, with correct quit help appearing later. Capturing after a fixed 0.2 seconds cannot ensure completion.

Keep the original inputs, 12 conditions, save expectations, full-state, exit, and terminal assertions, and the existing 10-second deadline. Wait for each case's Ctrl-C completion footer before screen capture and cleanup. Confirmed that the original assertion AST is unchanged. An external observation-only probe matched all fields of the original 12 on current Root and CI's old pinned a6cfde2 executable. The permanent script passed all 12 too. Product Rust is unchanged. Keep the original CI exit 1 in history and artifacts and rerun full CI in a new pinned checkout.

## Share a pure formatter for original-byte diagnostics in Engine

Before connecting global/substitute patterns to ByteText, move the Native decoder and display transformations from Ex to Engine together with set error formatting and its 1025-byte limit. format_native_message accepts bytes and format_native_error takes ByteText, while the old Ex wrapper retains the OsStr boundary. Confirmed byte equality with the destination after applying only module-name, signature/input adapter, and rustfmt changes to the old function bodies. No I/O, state, or display contract changes.

Keep pattern/replacement ownership and raw guard removal for separate changes. Preserve existing 2351 Rust tests, 10 standard commands, and 7 related Native groups. Freeze all 41 runtimes including auxiliary drivers for final comparison. Revisit only if the original Decoder or output behavior diverges.

## Shared ByteText patterns and diagnostics for global/substitution (baseline 8fdf8f0)

Preserve global/substitute's shared pattern slot, empty pattern reuse, and selection between actual search slot and last-used search value with ByteText. Keep existing str APIs as wrappers. Slice only the parsed pattern from the original source and pass its bytes to compile_text. Continue rejecting raw replacement/flags at this stage and avoid copying ordinary ASCII arguments just to check for raw bytes. Filename substitution and raw plus remain separate producers.

Use MessageLine to own Native's logical report bytes for global and original pattern bytes for substitution E486. Display uses the shared Native formatter. Keep existing typed messages in their original form without reissuing from String, and preserve bytes/display when combining with preceding option reports. Distinguish Native missing, every-line, and exception cases.

New physical input exposed lingering echo after global delete, which also affects direct ASCII delete. Native retains echo for settings/yank/copy/move, so clear completed echo at the existing mark-recording branch for successful Ex Delete while leaving global completion and line deltas generally unchanged. Before a readonly wait, retain current display ownership. Revisit if another delete context or slot, diagnostic, or real-screen difference reproduces against pinned Native. Keep the M3 parent and related MVP items open until the final 17 groups finish.


## 2026-11-17: Original ++bad bytes and distinct conversion paths

- With 128 real input values, pinned Big Vim 8.2.3995 (SHA d9409827efd0cabea67f21ded8f95a510bdeb00e7096ba646bb5ac99e132d2fe) accepted only raw80–BF/FE/FF as single-byte replacements and rejected standalone C0–FD and multibyte Unicode characters. Change file option parsing to ByteText input and internal consumed positions to distinguish original bytes from proxy str, retaining the existing unsupported Raw encoding diagnostic as a separate ParseError.
- Invalid UTF8/CP932/EUC-JP byte replacement emits the value directly, while invalid UTF16LE surrogates use character-value replacement. Change only shared append_bad to ByteText::push_bytes and keep existing Unicode processing. Check internal text bytes in 8 Native cases separately from actual read/write saved bytes for 136 cases including the original 128. Add permanent CI comparison.
- Preserve the initial compile dependency error, candidate rlib reuse due to an older mtime, and observer splitlines failure on U+0085 without counting them as product successes. Root acceptance covers 2405 Rust tests, 10 standard commands, terminal0 for all four 136/104/36/36 comparisons, no differences in source1239/runtime41/helper2, and successful io-runtime12-preserved archival. Raw encoding, filename modifier work, and M3 overall remain open.


## 2026-11-17: Original-byte consumption of filename delimiters and internal key substitution

- In 264 inputs, pinned Big Vim 8.2.3995 searched for the character value of the delimiter's first byte in Native UTF8 units and consumed only 1 byte from the end position. Use a private original-byte parser and return any continuation byte left inside ordinary UTF8 to the expanded value, preserving existing file/completion/shell consumption positions. Observe the old rejected raw FF delimiter input unchanged in Native, then test the correct request for the actual save target with its literal suffix and the completion notification.
- The substitution difference exposed by a raw80 fragment follows 16 Native literal, 4 quoted, and 12 capture cases. Give only literal values a fixed 3-byte KeyCode. Preserve original replacement/tilde expansion and case state, capture and quote normalization, and existing buffer finish behavior. Build the position table for packets inside Unicode once.
- Actual I/O comparison found infinite recursion on U+00AD caused by shared Ambiwidth width 0. Match Native strwidth/strdisplaywidth single1/double2 and regress Native command echo mixed with original bytes. Preserve combining marks rather than dropping them to avoid recursion.
- Isolated acceptance covers 2411 Rust tests, all 7 commands, and 265/136/2890/12/126 successful comparisons. Integration into Root requires separate full standard gates and actual Main comparison. The M3 parent, raw encoding/+command, M4–M5, final full CI, and performance remain open.

Root acceptance passed all 10 gates, 2411 Rust tests, and 6 comparison groups with pinned runtime41. The old ambiguous-width startup needle also failed with the saved old Root. Correct the observer to wait for the decoded initial screen within the same deadline, then accept 2 Native/Root conditions separately. Confirmed preservation of all evidence, matching runtimes in both comparisons, and a source diff of only one observer file.


## 2026-11-17: Real PTY wait exit race and a mock diagnostic screen

Latest clone full CI stopped with screen undefined while extracting actual wait functions. Adding a mock diagnostic screen to the namespace exposed 2 actual races where the process exited between predicate evaluation and process.poll. Recheck the predicate on exit, as in existing PTY waits, and fail if unmet. Preserve deadline, unexpected exit, and already-satisfied contracts. Accept only the 2 Python files based on all 5 tests and the original 20 Native/Main conditions. Full CI remains open.


## 2026-11-17: ByteText for +command and register normalization of non-scalars

+command unquoting and deferred execution already own ByteText, so remove only blanket rejection of original bytes. Capture post-load text, inner diagnostic, outer report, and cursor in 6 real Native PTY cases. Observe the original barless rejected input in the same Native and strengthen the pre-request rejection test into assertions for read, inner E492, and completion. Keep raw encoding rejection.

The surrogate splitting found by additional physical Main input was also captured in Native with the same Ctrl-R% input to rule out fixture differences. Old buffer_text projects to String and splits only complete Native non-scalar UTF8 into per-byte Latin1 characters. Normalize Native units to ByteText, preserving existing conversions for invalid standalone bytes and scalar aliases, LF and NUL, trailing LF removal, and cursor behavior on partial characters. Exclude observer failures using non-UTF8 config lines or unimplemented source/silent!/qa from success counts.

In isolation, all 2414 Rust tests and 7 commands passed, along with 6 new Native/Main/driver cases, 14 old cases, and 8 old Main PTY cases. Preserve pinned source1247/runtime6/helper1. Root remains open pending all standard gates and the same 3 comparisons. Keep the M3 parent and 62 remaining items, final full CI, and performance open.

Root acceptance was verified by gates14's 10 commands and 2414 Rust tests, exit0 for all 3 comparisons, zero audit differences in source1247/runtime41/helper2, and completed root-runtime1-preserved archival. Raw encoding and the M3 parent remain open.

Represent an empty fixture error by explicit - instead of a trailing tab. Audit all 6 conditions for identical inputs, expected saves, and error bytes to the original representation. Reaccept with final gates15's 10 commands and 2414 Rust tests, all 3 root-runtime2 comparisons, and completed archival.


## 2026-11-17: Separate initial rendering observations from terminal packets

Full CI for fcc06e4 hung during silent mapping startup. Fixed physical escape sequences miss alternative packet splits for the same initial row. Move the 4 analogous silent/macro/repeat/undo entry points to a shared wait for the decoded initial row. Preserve the 10-second deadline, inputs and expectations, cursor before and after ESC, and all silent footer comparisons. Accept only 5 Python files based on 5 wait tests, 18/8/4/7 conditions, pinned source1248/runtime41/helper1 audit, and complete archival. Product Rust is unchanged.


### Original-byte encoding names and thread locale

`Encoding::Named` stores names in ByteText and applies existing ASCII normalization to original bytes. String projection alone changes names passed to libc, so construct the converter CString from original bytes. Native follows libc name resolution and environment locale and can recognize non-ASCII names. Based on direct Native observations for Unicode ÿ and ascii//translit, retain a private newlocale/uselocale guard until the conversion descriptor closes, then restore the thread's original selection. Leave process-wide setlocale untouched. Preserve existing unknown ASCII fallback and ordinary/force save rules. Evidence is in /tmp/rust-vim-raw-encoding-fcc06e4. Accepted with Linux pinned Vim8.2.3995 in C/C.UTF-8. Reverify against actual references if expanding to other OSes or libc implementations.


### Unicode truncation and conversion-failure diagnostics for shell input

756 pinned Vim conditions confirmed that shell tempfiles send the low 16 bits for UCS2 and surrogate pairs with values wrapped to 20 bits for UTF16 even above the limit. Wire only shell_input to dedicated writes. Ordinary files retain rejection of unrepresentable characters and target protection. This preserves the previous design decision for the 8 UCS2 truncation cases. Share Named non-Unicode processing, locale guards, 2-pass/chunk input consumption, and interrupt checks.

Keep E213/E482 for unavailable-codec tempfile input. When an available codec cannot convert a character, return all of Native's E513, warning, and E482. A generic Japanese message also differed from Native's Main acknowledgment, so use existing input_diagnostic. Evidence comes from 28 new Native and 4 Main comparisons of real bytes, resumption after confirmation, original file, and TTY. Reverify if locale or pinned Vim changes, or additional Unicode formats, chunk boundaries, or other input origins provide counterexamples.


### Replace the dummy line when reading a file into an empty buffer

In Vim 8.2.3995, regular read/++edit and address 0 replace an unnamed empty buffer's dummy line with loaded text in the tested empty-buffer and empty-file cases. Correct the existing read_as_edit expectation that retained the blank line, based on 16 primary observations and reproduction of the extra line in old Root. Keep cases and assertions and add an independent regression for no-EOL text, cursor, and undo restoration. Record replacement of the empty line as Linewise deleted=1. Inserting before or after lines of nonempty buffers still follows the address. Verified with 12 new Native cases, 1280 old cases, and 2420 Rust tests in Root. Primary evidence is in /tmp/rust-vim-set-file-options-9a55a31. This covers only the read boundary. File MVP and M3 overall remain open.


### Separate the logical fileencoding name from the existing save-format API

Vim fenc is empty for an unnamed buffer, while the existing FileOptions/SaveFile API defaults to Utf8. Switching the whole FileOptions default to Internal broke existing file_bad_override/read_as_edit tests. Store the logical name in existing buffer_options as OsString and keep the I/O FileOptions DTO. Move encoding-name canonicalization to a shared Core constructor so temporary Ex ++enc and Registry setters use the same byte rules. Compute metadata-derived modified only from differences between current logical name/raw format and the saved baseline, without adding text history. Let the save request own its logical name and preserve current settings at response time. Native empty ff differs from dos but saves CRLF, so distinguish it as FileFormat::Empty. Primary observations are 114 traces for state1–4. Implementation acceptance uses verification including 336 permanent conditions separated from cases depending on unimplemented options. nomodified/nomodifiable and fencs/ffs remain outside this change.


### Undo baselines for options adopted by read and empty reads

Update fenc/ff adopted automatically by read++edit to that read's metadata baseline. Native does not roll back adopted settings when undo restores text. It restores modified according to the text's saved state. Comparing them directly as if set explicitly leaves a false modified flag after undo for unnamed UTF8 adoption or Dos adoption. An empty file read into an originally empty buffer creates a modified state, while an empty file read into nonempty text or empty shell output does not. Record an empty Transaction in the existing undo header only for ordinary empty buffers, and leave unloaded startup argument reservations to dedicated handling. Evidence comes from 8 new Native traces, 3 empty-shell conditions, preliminary red and 8 related Ex tests. Judge acceptance with the expanded 370 conditions and all standard verification.


### Determine modification on empty file read from the original buffer

21 additional Native conditions and 2 named empty-file cases confirmed that empty file and BOM-only reads change the text-version tick and modified only when the original buffer is empty. An empty read into nonempty text updates only the automatic metadata baseline without recording a text change. Add an empty Transaction only for an empty read into an empty buffer, and use the existing dedicated undo and lazy loading for reserved unloaded startup arguments. This preserves the 2 existing no-change read assertions and startup report retention while meeting the new metadata and undo behavior. Correct the earlier generalization that empty file reads always mark modified to this condition, and judge acceptance with 442 comparisons retaining the original 370 and all standard verification.


### Own fileencodings in issued requests

Declare fileencodings/fencs as Global Str and preserve candidate spellings and duplicates in storage. When creating an I/O request, normalize each candidate using Core's existing encoding constructor and pass it in FileIoOptions.encodings as an owned fixed-length boxed slice. None denotes the design's 4 static defaults. Fold identical canonical lists to None to preserve existing LoadFile and default decoding. A Vec made Effect's largest variant exceed the next by 201 bytes, stopping clippy. Use a 16-byte boxed slice for candidates that never resize after issuance. Avoid suppressing the warning or boxing the whole Effect.

An empty list string tries current fenc, while an empty comma-delimited element selects Internal immediately. Based on additional Native192/48/3, snapshot global fenc for new files and the target buffer's fenc for read/filter/reload of the same file. Native and preliminary Engine failures confirmed that existing find_named_buffer missed a leading CurDir comparison. Align names, aliases, and startup names using the same Path components comparison. Avoid lexical collapse of ParentDir or symlinks and keep FS I/O out of Engine.

Connect candidate selection in the new module to existing UTF8 legacy and tail processing and forced/named/unicode conversion, preserving BOM and input between candidates. Do not count the forced fallback for unavailable Named as candidate success. Eight Native cases confirmed that automatic ucs-bom removal takes precedence over ordinary read keep_bom. Judge acceptance with 1550 permanent cases keeping the original 1251 first and appending scope/reload/BOM and empty-conversion/drop cases, plus 5 real Main cases and existing codec regressions. Additional observations confirmed an eol difference on BOM-only automatic Unicode reads, so keep default eol for regular/recovery files and tempfile application based on Decoded.empty_buffer. Preserve the pure decode API and the distinction between 0 lines and one empty line. The designed default list differs from stock Vim, so record the reason in known-differences and use the same list on both sides of comparisons. Keep fileformats, set/map/file MVP, and M3 overall open separately.


### Connect endofline to existing FileOptions and the saved baseline

Register `endofline`/`eol` as a buffer-local Bool defaulting to true and synchronize it with FileOptions.endofline during load. The explicit setter changes only FileOptions and adds no Transaction to text version or undo. Include eol in the existing fenc/ff saved baseline and use the request-time value only after a successful full save to the same name. Keep changes made while saving when the response arrives.

In 12 pinned Vim sequences with 108 states and 6 additional empty-buffer states, setglobal noeol kept current eol and enew restored true even when global was false. Use the existing set parser for explicit copying via setlocal eol<. Keep the existing design to preserve the end of line despite Vim's default fixendofline and specify nofixeol in Native differential tests. Accept the addition only after final standard verification and Native comparison pass.


### Read-request ownership and initial conversion range for fileformats

Declare fileformats/ffs as global Str with default unix,dos. Unlike fileencodings, append and prepend operations do not introduce duplicates. Preserve existing duplicates and trailing commas as written. Reject invalid elements before updating values or metadata. An empty list uses local ff for read/filter/reload of the same file and global ff for a different file or enew. Keep a raw empty ff distinct from Dos.

The request owns the first candidate and allowed set as value types. Based on 990 pinned Vim sequences and 4950 intermediate states, plus scope112/priority72/chunk80/boundary234/header30/BOM boundary108/retry50, select Mac based on the first CR/LF positions and counts in the initial range. If inconsistent LF occurs after selecting Dos, fall back to Unix without retrying Mac. Binary distinguishes physical Unix from first-candidate metadata, and ++ff has highest priority.

The initial range in original input bytes is UTF8 65536, Latin1 32768, CP932/EUC-JP 8192, builtin UTF16/UCS2 43690, and UCS4 43688. The first read trying ucs-bom uses 8192 and carries that limit to later candidates when skipping for no BOM or unavailable codec, but clears it when retrying an actual conversion failure. Keep existing candidate success and bad policy and include this read state in the internal selection result. Pass text save format and logical emptiness to existing handling.

The 5642 permanent conditions comprise original 4950 + 686 additional + 6 reset and always compare with actual Native. The isolated version passed 10 standard commands, 2464 Rust tests, and all 9 groups, then archived evidence before integrating into Root. Root also passed 10 standard commands, 2464 Rust tests, and 8692 conditions across all 9 groups. Accept the sub-item after confirming the full source1276/runtime40/helper audit, archival, and reload. The set/map/file MVP and M3 overall remain open.


## Ordering of modified settings and save responses

Declare modified/mod as Buffer Bool. Only local queries return the current value combining text, metadata, and recovery state. Store global separately and do not inherit true in enew. Manual settings use existing Core undo-node force_modified/unreported_state without advancing text version, undo sequence, or save count. After nomodified, both current and original saved states are clean, and undo/redo restore each node's flag. Invalidate manual settings on nodes that actually change text. Keep modification history in Core.

Core records a monotonic generation and target state version for each manual setting. A save request captures the undo sequence, actual saved state version, and generation. Its response preserves explicit settings for the same text state made after the request, and remaps the cleared node's unreported state to the actual saved version. Only regular saves increment the save count. Recovery completion shares flag finalization without increasing it. Tag saved fenc/ff/eol with the last explicit clear generation so an old response cannot overwrite a later clearing baseline. Even if the same open undo group grows, use the saved version from the request rather than inferring it from the current response-time node.

Initialize existing history containing recovered text as modified. Apply the recovery-derived OR only at Core manual generation 0, and use each node's flag after an explicit setting. Clearing preserves the recovery descriptor, backup, conversion warnings, and ordinary same-name save guard, and allows quit if there are no modifications. Separate bulk all reset from the ordinary nomodified setter, and leave the saved format baseline when clearing the flag. Native's bulk default reset bypasses individual setters and save_file_ff ([Vim 8.2.3995 option.c](https://raw.githubusercontent.com/vim/vim/v8.2.3995/src/option.c), [change.c](https://raw.githubusercontent.com/vim/vim/v8.2.3995/src/change.c)). To match the design that preserves trailing newlines, keep Native nofixeol after all& in comparisons. Mechanically confirmed that the original 320 observations stayed the same.

At baseline 032c5eb, the working tree passed 2489 Rust tests including 25 new tests (Core10/Engine12/Ex3) and 10 standard commands. The new 392 states and 7 real PTY pairs passed, as did all 15 existing groups for newlines, codecs, read/edit, undo, and save. Confirmed pre/post audits of source1281/runtime40/helper2, archival, and reload. Keep the preliminary 30 differences, 6 additional bulk differences, preliminary recovery bulk-clear failure, and auxiliary observations using system Vim separate in the original evidence. Evidence is in /tmp/rust-vim-modified-032c5eb-audit and /tmp/rust-vim-modified-70ca9e0-audit. modifiable/ma, unimplemented options, set/map/file MVP and the M3 parent, M4–M5, and final CI/performance remain open.

### Edit eligibility and undo addresses

Check edit eligibility where Engine chooses editing operations and at the Ex entry point. Distinguish the range that can be configured from the range that rewrites text, and preserve permitted absolute history movement. Ordinary read retains the original empty line in an empty buffer, matching observed Vi mode. After approval of a reversed undo range, preserve the question and report through time formatting. See [modifiable-option-plan.md](modifiable-option-plan.md) for the reference and evidence.

## M3 appending to existing files

`:w >>` shares inode-preserving direct writes and recovery backups for existing files. Make the backup durable before appending and restore the original length on ordinary write errors. If forced termination leaves a partial append, the original bytes remain as a prefix and can be restored from the backup created during the operation. A link's target is appended to on the same inode. Forced creation syncs a temporary file and commits it without overwriting a competing destination. Continue verifying read-permission and target-type differences to ensure a full backup when writing existing files.

For a target the owner can open write-only, take an exclusive inode lock and temporarily add owner read permission for backup. Reopen through the retained descriptor and restore the original mode before backing up and appending. Restoration uses the verified backup and can proceed with target write permission. Forced termination between mode change and restoration can leave the added permission. If the process is not the owner and has no read permission, it cannot back up all bytes. Measure the new-file mode by creating an empty file with 0666 in the target's parent directory. Preserve the process-wide umask, and apply the mode and publish only after syncing saved data.

## 2026-11-24 Reported match endpoints in single-line substitution

Pinned Vim case-insensitive literal search can report an endpoint outside the line or inside a UTF-8 character when input and pattern character widths differ. rust-vim search and counting continue to use the reported endpoint, while single-line substitution edits up to the actual line boundary. When inserting the entire match into replacement text, validate capture boundaries and report invalid endpoints with E43. Ordinary substitution discards prepared edits, while confirmation commits valid edits already accepted.

Reference Vim's saved output can include bytes read outside actual input. rust-vim generates the saved result from bytes present in the target buffer and the replacement string. Keep the original 44 cases with the same saved-byte criteria and record the remaining mismatches. [Boundary investigation](native-substitute-boundary.md)

## 2026-11-24 Filename reference numbers and unrecognized suffixes

Numbered buffer references reproduce pinned Vim's signed long-to-int conversion and input consumption separately. In Vim, even a positive long can reference 0 or an enrolled number after conversion. Replace the previous unsigned upper-bound rejection and use the same numeric parsing for file operations, shell, completion, and VimInfo references. Ordinary filename parsing resumes where recognized modifiers end, so append unrecognized suffixes to the original name as well.

## 2026-11-24 Empty temporary file format specifications

Pinned Vim accepts empty values for `++ff=` and `++fileformat=` and resets the internal forced format to 0. rust-vim clears request `format` and uses ordinary read detection and the buffer's save format. Keep the empty buffer option `:set ff=` as a setting value as before.


## 2026-11-24 Negative shiftwidth and scope

Pinned Vim 8.2.3995 `set_num_option()` corrects a negative shiftwidth in the current Buffer after setting a numeric option. The new-buffer value specified with `:setglobal sw=-2` is retained as-is and inherited when another Buffer opens. The previous design applied the lower bound in both scopes, so match pinned Vim's scope and diagnostic order. Bulk resets skip individual numeric validation. Pinned Vim consults `tabstop` or the first `vartabstop` when correcting the value. Current tab width is 8. Connect the correction when introducing those options.

## 2026-11-24 Comparing file reads that add no lines

Compare ordinary `:read` and `:read ++edit` with pinned Vim 8.2.3995 running in Normal mode via `--not-a-term -S`. The prior `-es` enabled Ex mode, causing `ex_read` to delete the empty buffer's dummy line. Match actual terminal and Normal mode results by preserving the dummy line, modified flag, and pre-read undo reservation when no lines are added. Keep all 442 comparison conditions, observation fields, and actual saved-byte checks. Follow the existing design for default differences in trailing-newline writes and use `nofixeol` on the Vim side.

## 2026-11-25 Load default values during bracketed termcode completion

Pinned Vim's `set_context_in_set_cmd()` resolves `<t_xy>` with `get_special_key_code()` and loads it into the input table from termcap when empty. A later bare-name query sees the loaded value even if Escape cancels immediately after Tab or Ctrl-D. Revise the previous read-only candidate generation design so Ex returns codes to register along with candidates, then Engine registers them during actual interactive completion. Library candidate queries retain the previous return value. Revisit if another terminal profile or input path behaves differently.

## 2026-11-25 Set terminal codes through key-name notation

Pinned Vim `find_key_option()` treats bare and simply bracketed `t_xx` specially. For key notation such as `<*t_xx>`, `find_special_key()` registers the termcap string in the input code table, so the setting changes the input code even when an output option shares the 2-byte name. Restrict the previous rule against registering output termcodes in the input table to the ordinary output-option setter path. When adding profiles, also compare names with different input codes, termcap strings, and output-option defaults.

## 2026-11-25 Order of empty-filter detection and shell quoting

Pinned Vim 8.2.3995 applies `shellquote` to the history-expanded command in `do_bang()`, passes it to `do_filter()` for empty detection, then adds temporary-file redirection in `make_filter_cmd()`. Limit previous empty detection to cases where `shellquote` is also empty. Put the quotes inside the temporary-file group and save the pre-quote string in history. Setting `shellxquote` alone does not affect empty-command detection.

## 2026-11-30 LSP documents follow loaded buffers

The first LSP integration tracked only the active window's buffer and sent `didClose` when the window switched. rust-analyzer then republished the closed file's diagnostics from the file on disk without a version, and those positions were applied to the unsaved buffer when the user came back (observed with `:lspdefinition` to another file followed by `Ctrl-O`). Keep every loaded buffer with a file name open in the server and close it only when the buffer is unloaded or renamed, as other LSP clients do. Revisit if a server's memory use per open document becomes a problem.

## 2026-11-30 Carrying diagnostics across edits

rust-analyzer does not republish diagnostics after `didChange` (no publication within 35 seconds after an edit in a probe), so diagnostics must move with the text. Each buffer reports line edits since the previous request through `Buffer::take_anchor_changes`, separately from the renderer's `take_line_changes`, with an instance ID so a replaced buffer cannot be mistaken for continued history. Diagnostics on unedited lines move by the line delta; diagnostics on edited lines are dropped until the server publishes again. Column positions are not adjusted because an edit on the line drops the diagnostic.

rust-analyzer also publishes `cargo check` results, which describe the file on disk, under the current document version. Two server-independent rules keep them in place: a diagnostic identical to one received earlier (since the document was opened or saved) also carries its first position, and a position that does not fit the published version's text but fits the text last saved also carries that saved position. The engine prefers the earlier position when the edits since then can carry it and otherwise uses the published one. A stale position that happens to fit the edited text is still shown where the server put it until the next save.

## 2026-11-26 Appending to existing files without obtainable read permission

Pinned Vim 8.2.3995 writes directly to a target opened for append only. On Linux, if a file owned by another user grants write permission alone, opening an append descriptor can succeed while reading old contents and changing mode are denied. Apply the existing guarantee of syncing every original byte and restoring the same inode by returning a save error before writing to an unbackable target, for both ordinary and forced append. Recording only original length cannot distinguish bytes appended later by an external process, and truncation during rollback could lose those writes.

Compared ordinary and forced append on an isolated mode 0002 file with executing UID 1000 and owner UID 1001. rust-vim preserved old contents, inode, owner, mode, and original edit target and stopped subsequent `:set number`. Pinned Vim appended to the same inode and executed the subsequent setting. Evidence is in `permission/observations.json` under `write-only-acceptance-latest` and each condition's syscall trace.


## M4 terminal paste data type

The paste event carries `ByteText` so undecoded terminal bytes reach existing editing and save paths without replacement characters. Revisit if the specification changes to require UTF-8 terminal input.

## M4 rendering snapshots

The design's test strategy specifies `insta` without a version, so pin 1.49.0 as a development dependency of `rv-view` only. String snapshots suffice, so disable default features. Keep production dependencies unchanged. Revisit if toolchain compatibility changes or new frames are hard to compare in the existing representation.

## M5 Rust grammar

Use the design's `tree-sitter` 0.27.1 and pin official `tree-sitter-rust` 0.24.2 because the design leaves the grammar version unspecified. Start with this combination to produce Rust syntax trees and verify incremental parsing. Revisit if the grammar ABI changes or when handling file types for grammars beyond Rust.

## Golden test observation scope

The editing DSL observes text and the logical cursor. If rendering breaks in a narrow terminal while both remain the same, or if actual saved bytes differ, also pin observations at the terminal or file reached by the reproduction. Capture expected values for reference-matched behavior from Vim 8.2.3995 and also run the original differential tests. Check how expected values change when updating the reference Vim.

## 2026-12-01 More grammars

Add the official tree-sitter grammars for Python 0.25.0, JavaScript 0.25.0, TypeScript 0.23.2, Go 0.25.0 and Markdown (`tree-sitter-md`) 0.5.4, pinned like the Rust grammar and chosen by file extension. TypeScript and TSX use the TypeScript query followed by the JavaScript one, which the TypeScript grammar extends; JavaScript and TSX add the JSX query. Markdown parses only the block grammar: headings, code blocks and link destinations are highlighted, while inline emphasis and code spans, which need the separate inline grammar over each inline range, are not. Its `text.*` captures map to the existing kinds (title to keyword, literal to string, URI and reference to constant), so no new highlight groups are needed. A buffer whose extension changes to another language gets a new parser.

## 2026-12-01 Extensions on by default

The `rust-vim` crate enables `syntax`, `lsp` and `lua` by default, so a plain `cargo install` gives the full editor. `--no-default-features` still builds without them, and `scripts/ci-build.sh` builds that configuration so the M5 requirement that the project builds with extensions disabled keeps a check.

## 2026-12-01 Everyday vocabulary

The M1/M2 stage table left out most commands Vim users type all the time (`f`, `%`, `*`, `>>`, `Ctrl-F`, `ci{`, `autoindent`, `Ctrl-W`, `Ctrl-N`, ...), so the goal "everyday operations match Vim" was not met in practice. [The plan](everyday-vocabulary-plan.md) adds them. Decisions made on the way:

- **Reference Vim for the new commands.** Pinned Vim 8.2.3995 could not be built in the environment where the work was done (building it was refused), so `scripts/differential-everyday.py` and `scripts/pty-everyday.py` compare against the system Vim (9.1) with `-u NONE -N`. Where 9.1 is known to differ from 8.2 the 8.2 behavior is implemented and the case is checked by a unit test instead (Visual `P`, which only gained "keep the register" in patch 8.2.4242). Where the 8.2 behavior is not known, 9.1 is followed and noted: `H` with a count stays inside the window, and `vi[`/`vi{`/`vi<` on a one-character inner area do not grow (the original `vi(` keeps its verified behavior). Revisit by running both scripts against pinned 8.2 (the Docker image).
- **Revisited against pinned 8.2.3995 (2026-12-01 bug hunt).** With 8.2.3995 built from its upstream source, `differential-everyday.py` matched 7,680 of 7,686 cases. Both noted 9.1 choices were wrong for the reference and now follow 8.2: `vi[`/`vi{`/`vi<` grow from a one-character inner area like `vi(`, and `[count]H` counts from the top line without stopping at the window, with `cursor_correct()` outside an operator (also for `L`). The remaining differences were the open `Ctrl-O` item in the plan, now fixed, and a regression of that work; see [the bug ledger](bug-ledger.md).
- **Top line before screen commands.** The engine never kept `topline` in sync with the cursor; the view did that while drawing. `H`, `M`, `L`, `Ctrl-F`, `Ctrl-B`, `Ctrl-E`, `Ctrl-Y` and the `z` commands need the top line Vim would have after the previous command, so the engine calls a host function first (`Editor::set_viewport_sync`); the application installs `rv_view::update_topline`, which runs the same Vim-compatible scroll logic as a redraw without drawing. Without a host function (engine-only tests) the stored top line is used.
- **Insert completion sources.** `Ctrl-N`/`Ctrl-P` use the current buffer and then the other loaded buffers (Vim's `.`, `w`, `b`). Unloaded buffers, tags and included files (`u`, `t`, `i` in 'complete') are not searched; 'complete' itself is not an option yet.
- **Completion menu drawing.** The menu is drawn by the view over the frame (Pmenu/PmenuSel styles) with Vim's minimum width of 15, below the word or above it when there is no room. There is no scroll bar; the visible window follows the selection.

## 2026-12-01 Quickfix

[The plan](quickfix-plan.md) adds the quickfix list. Decisions made on the way:

- **Parsing is a port, not a reimplementation.** `rv_engine::quickfix::errorformat` follows Vim's `efm_to_regpat()` and `qf_parse_line()` step by step, including the state Vim keeps between lines (multi-line entries, `%>`, the directory and file stacks and `qf_guess_filepath()`), and compiles each format with rv-regex in string mode with case ignored, as Vim does. Parsing asks file system questions (`%D` directories, `%O`/`%P`/`%Q` names, the guessed path), so it runs in the application's worker behind `Effect::ReadQuickfix`; the engine stays free of I/O. `scripts/differential-errorformat.py` compares 341 cases with Vim's `getqflist()`.
- **`\f` in rv-regex.** The patterns Vim builds for `%f` use `\f`, which rv-regex did not support. It is now available when the caller passes an 'isfname' set (`CompileOptions::filename`); search patterns still report it as unsupported. Characters from U+0100 are file name characters as `:help 'isfname'` documents; Vim 9.1 looks at the low byte instead ([known differences](known-differences.md)). In 'isfname', `@` does not include U+00B5 (observed).
- **Running `:make` and `:grep`.** The command runs through the existing `:!` path with `<program> <shellpipe> <tempfile>`, so the output, the `:!` echo line, autowrite and the Enter prompt behave as for `:!`. `!` characters are quoted so they are not replaced by the previous command, and the previous `:!` command is restored afterwards, because Vim's `:make` does not change it. The temporary file lives in a private directory the application creates at startup (like Vim's `vim_tempname()` directory) and is removed after it is read. `$*` is replaced with the rest of the whole line before `|` is looked for, as in Vim, so `:grep x | clist` passes `| clist` to the shell when 'grepprg' contains `$*`.
- **`!` discards changes.** `:cc!` and friends unload a modified buffer without saving when 'hidden' is off, as Vim's `getfile()`/`do_ecmd()` with `ECMD_FORCEIT` do (observed: the change is lost), unlike `:buffer!`, which hides it.
- **Messages after `:make`.** When the jump does not move the cursor, when autowrite printed a message before the command, or when more commands follow on the line, Vim prints the `(N of M)` message before the screen is redrawn after the shell, below a cleared screen with a hit-enter prompt. rust-vim shows that state with a message output anchored at the bottom of an empty screen (`HistoryOutput::ends_on_blank_screen`), and output of the following commands continues it.
- **Global-local options.** 'makeprg', 'grepprg' and 'errorformat' keep a buffer value in the buffer's option map when set with `:setlocal`; `:set` sets the global value and clears the buffer's, `:set {option}<` clears it, and `:setlocal {option}?` shows the buffer's value (empty when none), as observed in Vim. There is no general global-local scope yet; other global-local options of Vim are not options in rust-vim.
- **Reference.** As for the everyday vocabulary, the comparisons use the system Vim 9.1 because pinned 8.2.3995 cannot be built here. The 9.1 default 'errorformat' (with the `gmake` lines) is used. Rechecked against pinned 8.2.3995 on 2026-12-01: 338 of 341 errorformat cases match (the three use `%e`/`%k`, which 8.2 rejects with E377), and every `pty-quickfix.py` and `pty-quickfix-session.py` difference except one message-lifetime step (bug ledger B26) comes from the default 'errorformat'; both are listed in [known differences](known-differences.md) and kept, because 8.2's default turns GNU make's error summary into a bogus entry.

## 2026-12-05 Screen roles follow Vim's default highlight groups

The screen drew only part of Vim's default highlighting, so several states could not be told apart: an error such as `"x" E212: Can't open file for writing` looked like a file report, a non-current window's status line looked like a line of text, vertical separators and the tab pages line had no edge, the selected quickfix entry was invisible, and a failed `Ctrl-N` replaced the mode with `E486` while successful completion showed no progress. Users of this editor already know Vim's visual language, so the rule is to give every screen part the role Vim's default highlight group gives it, rather than invent a palette:

- **Roles, not colors, in the view.** `rv_view::Style` names the role (`StatusLineNC`, `VertSplit`, `TabLine`, `TabLineSel`, `TabLineFill`, `Title`, `ErrorMessage`, `WarningMessage`, `QuickFixLine`, plus the existing ones); `rv-tui` maps each role to Vim's default attributes for the terminal's color count, with a monochrome fallback (reverse or bold) so the distinction survives `t_Co=0`. QuickFixLine uses the Search colors, as Vim links it.
- **Message severity comes from the message number.** The engine keeps messages as text, and every Vim error or warning it reproduces carries Vim's number. `rv_view::message_line_style` therefore colors a whole line as ErrorMsg when it starts with `E<n>:` (also after a quoted file name, as in `"name" E212: ...`) or is `Interrupted`, as WarningMsg for `W<n>:` and the search wrap messages, and as MoreMsg/Question for the hit-enter, more and `replace with ...?` prompts. The trade-off is that a printed line that itself starts with `E<n>:` (for example `:g/^E492:/p` over a log) is also colored; tagging severity at every message producer would touch about seventy call sites for that case.
- **Each status line has its own ruler.** With 'ruler' and split windows, every status line shows that window's `line,col` and position, placed and truncated as Vim's `win_redr_status()` does (18 columns from the right edge but not left of the middle, the file name cut on the left with `<`). Checked text-for-text against Vim 9.1 at 50 columns.
- **Insert completion reports its state with the mode.** `Editor::insert_completion_status` gives the submode title and `match N of M`, `The only match`, `Back at original` or `Pattern not found`, shown as Vim does after `-- Keyword completion (^N^P)` (`-- Omni completion (^O^N^P)` for language-server completion). With 'noshowmode' a miss is still reported as `E486: Pattern not found`.
- **Wide-character wrap marker.** The `>` standing for a double-width character moved to the next row uses the NonText color, like the `~` filler, so it is not read as text.

The PTY comparisons that need pinned Vim 8.2.3995 were not run in the environment where this was done; `scripts/pty-everyday.py` and the PTY scripts that do not need it were.

## 2026-12-05 Ex command attributes live in the command table

Every recent Ex feature (`:cdo`, `:windo`, `:vimgrep`, the LSP quickfix and symbol commands) edited the same handful of name lists in `rv-ex`: which commands take `!`, a range, line addresses, `++opt` or `+cmd`, which end their arguments like filenames, which complete filenames, and which support `:silent` and non-UTF-8 arguments. The lists had drifted: four LSP commands never completed, and nine filename commands parsed their arguments as filenames but did not complete them.

- **One row per command.** `CommandDef` carries `CommandFlags`, named after Vim's `EX_*` flags where the meaning matches, so a row reads like Vim's `ex_cmds.h` entry. Consumers ask the definition (`has(CommandFlags::XFILE)`) instead of matching names. Families that choose behavior (`is_print`, `is_buffer_navigation`, `is_batch`) stay predicates: they decide which handler runs, not how the line is parsed.
- **Implementation limits are flags too.** `SILENT` and `RAW` describe what rust-vim has implemented, not Vim syntax. They sit in the row because they were derived from the same kind of name lists and change when a handler gains support.
- **Equivalence before removal.** The flags were generated from the old predicates, and a temporary test compared all ten attributes for all 201 commands before the lists were deleted, so the refactoring commit changes no behavior. The two fixes that follow are separate commits with their own tests and observations.
- **Editor-only commands in completion.** Command-name completion still lists Vim's names from the recorded `commands.txt` in Vim's order. Commands Vim lacks come from the table and are offered only for a prefix no Vim command starts with, so completion for any prefix Vim knows stays exactly as the reference shows it.
- **Reference Vim without GitHub.** Where GitHub archives are not reachable, Ubuntu jammy's source package `vim 2:8.2.3995-1ubuntu2` (fetched with `apt-get source`) contains the same upstream release; built with the Dockerfile's configure flags, it passed `scripts/check-vim-reference.py` (version, patches 1-3995 and the four saved-byte controls). Its tarball is a repack, so its SHA-256 differs from the one the Dockerfile checks.
