# Native cell reuse after messages

The goal is to match the 4 ACK differences in 15 strict global read conditions, plus subsequent movement, editing, and redraw. Preserve buffer text, saved bytes, and undo/register behavior independently of display omissions. Add no known difference, omit no comparison phase, and remove no assertion.

Native drawscreen.c update_screen reinserts lines scrolled by a message and selects REDRAW_TOP if the screen is valid. win_update draws the top and changed range, skipping insertion scrolling if the change starts within the top redraw. In the original 3-line/1-line insertion, the next line's cells are therefore not reused and are missing from the physical screen. Ctrl-L restores them.

In 8 additional executed conditions (3/6/30 lines, 1–3 inserted lines, positions 0/1/5), insertions within the top region leave missing cells, while later insertions display normally. Movement retains omissions, as do edits/undo above them. Editing at the missing location or pressing Ctrl-L restores them. These observations rule out a full redraw based solely on buffer version changes.

Implementation order follows.

1. Add Core notifications that accumulate and expose edit-induced logical line ranges and line count deltas. Derive them from existing line editing entries and notify for character edits, no-ops, multiple edits, and undo. Preserve text and the existing changed_from contract.
2. Engine exposes full redraw generations for Ctrl-L/resize and restoration policy for global file read history screens as neutral data. It owns no terminal cells or FDs.
3. View retains the original history background and changed range, then composites Native top redraw, changed lines, and untouched cells at ACK. Reuse cells during movement, repair changed lines, and discard on full redraw.
4. Keep the original 15 conditions and compare the 8 above, subsequent keys, incremental scroll, widths, and number display against Native. Keep the checklist open until the strict script can be added to CI.

Core notifications leave displayed content intact and hold fixed-size range information. Existing Snapshot validation and undo history stay intact. Inferring changes solely from content differences cannot represent cell repair by no-op replacement. Revisit this contract if multiple-line changes go unreported or additional observations show Native always redraws unchanged lines.

## Further counterexamples and current implementation

Core LineChanges holds fixed-size first/end (current line coordinates, possibly equal at a deletion boundary) and line count delta from line editing entries. Subsequent insertions/deletions move the previous lower bound. Retrieve it with take_line_changes. Text/Snapshot/undo are unchanged, and no-op line edits also notify. 3 tests checked edits to another line after insertion, consuming notifications, no-ops, coordinate shifts on deletion, and undo. Connected to View through Engine.

In the additional 30-line observation, 21j/j after ACK moved Native's cursor to row23 without shifting topline, and omissions remained. Ctrl-L restored the original lines. Overlaying cells only after normal ensure_cursor_visible resolves the position is insufficient. The next implementation handles valid viewport ranges, including Native w_lines/approximate botline, together with cell reuse. Editing or undoing text at the top will not clear all omissions below.


## Engine/View integration verification

Engine adds a cell reuse policy to global file read completion history output and exposes Ctrl-L/resize generations. View consumes change notifications and retains the history background, line heights, and scroll amount from output. At ACK it composites untouched rows from the original screen with cells drawn for the top and changed ranges. Later partial edits update only changed lines, and viewport changes/full redraw discard cached cells. Buffers for measurement created from Snapshot have version 0, so retain the actual version separately.

All phases/save/restoration matched for the original 15 conditions in screen-cache-candidate-strict15. The 8 Native conditions and incremental scroll also matched ACK/text cells/cursor. However, in 3 original conditions with short 3/6-line files, only Native retains history reporting on the bottom row on G after undo. Permanent scripts/pty-read-screen-cache.py keeps comparisons of all inputs/phases including G/Ctrl-L and fails on these 3 differences. Track them as separate unfinished work without adding a known difference. Add the script to CI after fixing message display lifetime.


In the next 2 counterexample pairs, Native retained the history message after x/rZ following undo. Buffer version alone is insufficient to clear the footer. J repairs missing text in Native, while the current candidate still reuses cells below. Keep /tmp/rust-vim-screen-cache-footer-invalidation.py/.json and metadata and distinguish ACK15 completion from unfinished subsequent operations. Investigate redraw triggers for line count changes next.


## Subsequent operations and regular history implementation

Track displayed line correspondence as line/rows/valid, adjusting and invalidating line numbers with Core's change range. Find the lower changed boundary using valid lines and redraw the tail if no anchor exists. With an anchor, scroll cells by the old/new row height delta and draw the exposed bottom from logical line numbers. Handle J's missing anchor and dd's bottom row22 separately without always redrawing everything. Round the top redraw boundary up to the end of the current logical line.

move.c scroll_cursor_bot/scrollup and drawscreen.c recursive updates scroll again once only when approximate and updated botline differ. GDB captures for wrapped-read/tail and unwrapped directly confirmed those values and w_lines. Ctrl-L rebuilds cells while retaining resolved position, and resize advances the geometry generation too. A unit test reproduces Root app.rs calling prepare twice. Saving the resolved cursor during prepare makes it idempotent. Recalculate bottom after full redraw so the next 22j does not use a stale approximation.

Keep the history footer separate from text cells, discarding it on viewport/metrics/resize/Ctrl-L or another display. Since screen.c win_del_lines/win_ins_lines request command-line redraw, clear the old footer only on actual line scrolling. Tail redraw alone does not clear it. Tracking line correspondence after regular undo recognizes noro J/dd scrolling without special cases for ro/noro flags or input strings. Regular history line correspondence serves only footer decisions, with text and viewport left to existing logical rendering.

A prototype reusing text cells for regular history misplaced display rows after inserting 80 columns. Limit text reuse to reads with a restoration policy and also assert regular text matches stateless rendering. Further Native observations showed that the insertion cursor at exactly the line end sits on the next screen row without pushing down the text. Remove Painter.prepare for drawing the cursor and separate Virtual cursor from text line height. Run 25 pairs retaining the original 20 and adding noro movement/J/dd/80-column insertion, 2 regular undo pairs without read, and 12 old/new View tests.
