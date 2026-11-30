# Preliminary expandtab observations

## Status

Investigation notes for advancing binary-related settings in M3. Implementation of regular Tab and repeat began on a working tree based on 41722f3.

We ran pinned Vim 8.2.3995 (SHA d9409827efd0cabea67f21ded8f95a510bdeb00e7096ba646bb5ac99e132d2fe) in Normal mode. Across 3 starting states (ASCII, Unicode with combining characters and existing Tabs, and an empty file), we captured 177 states covering scope, regular Tab, position, quoted input, Backspace, binary, global binary, new buffers, all reset, noma, and reload. All original files were byte-identical. We confirmed saves and matching pre/post Native/helper hashes and modes. Evidence is in `/tmp/rust-vim-expandtab-research-f8a8c01-audit/native1-preserved`.

## Observations

- expandtab/et defaults to false. With expansion enabled, a regular Tab inserts spaces up to the next tabstop boundary from the insertion point. At the initial position it inserted 8 spaces. Repeating with `.` inserted 1 space because it recalculated from the new column.
- The last-insert `.` register holds Tab (byte 9) instead of the actual 8 spaces. After setting noet, `.` inserts a Tab. Keep expanded spaces out of redo input.
- A Tab after Ctrl-V is literal even with et, and the `.` register holds bytes 22,9. Regular Key::Char Tab and the Native value from quoted input must be distinguished.
- With the defaults softtabstop=0/smarttab=false, Backspace after the 8 spaces created by Tab deletes 1 space, leaving 7. The `.` register holds the input bytes 9,8.
- `set bin` after `set et` resets both local and global et to false. Setting et again while bin is on and setting bin again still resets it to false. nobin restored the initial value. Storing a simple Bool is insufficient.
- `setglobal bin` alone did not change local or global et. enew then inherited et=true/bin=true, and setlocal nobin made local et=false. Investigate global-only settings separately from Both/Local, and saved-value initialization separately from new-buffer copying.
- We also captured et/bin/nobin changes during noma. Do not apply the same E21 check as ff/fenc indiscriminately to et.

## Implementation entry points inspected and remaining checks

Regular Tab in `insert.rs` generates spaces from the text's virtual column to the next 8-column boundary. Text character width calculation is shared with existing motions and excludes screen-edge wrap adjustments. The recorded key remains Tab, so repeat reevaluates the setting and column. Preliminary comparisons confirmed E518 and literal Tab. After implementation, 2 dedicated tests passed, and text, cursor, local/global settings, and the last-insert register matched in 63 states covering scope, repeat, position, and Backspace with ASCII, Unicode, and empty files. Evidence is in expandtab-baseline.json, engine-green1.log, and expandtab-comparison1.json in the same audit.

For binary interactions, inspect the settings entry point in `options.rs` and read-time application in `file_io_options.rs::set_buffer_binary`. In the pinned source, `option.c::set_options_bin` saves the value on a transition from off to on and disables it even when on is specified again. A transition to off restores the saved value. Explicit ++bin, global-only updates, all reset, and new buffer creation are in the original 177 observations. Quoted input, startup continuation, real PTY, and full workspace verification remain. Interactions with textwidth, wrapmargin, and modeline remain under their respective items.


## Saving and restoring values for binary

Supplemental observations of pinned Vim showed that setglobal bin/nobin did not update et directly regardless of local bin. set bin/nobin saves and restores values for both scopes based on the preceding local bin. It retains earlier saved values after restoration. Turning on bin locally and then clearing it in Both restores the saved global value again. New buffers inherit explicitly set values and start with a default false local saved value. A regular reload does not suppress et again. Explicit ++bin suppresses et even if bin is already enabled.

The saved value uses existing option storage and is excluded from public definitions and new-buffer inheritance. Reset binary before expandtab so all& ends with default false for et. Preliminary records are binary-red1.log and retained-red1.log. The first comparison of 177 conditions matched 174, and the 3 quoted Tab mismatches were retained in expandtab-comparison2-first.json.

After the fix, all 1618 Engine/Ex tests passed. The original 177 conditions still matched in 174 cases, with 3 quoted Tab mismatches remaining. All 51 additional binary setting states matched, and 2 read input files were checked before and after saving. Results are in engine-ex-binary1.log, expandtab-comparison2.json, and binary-extra-comparison.json.


## Quoted input in Insert

Reuse existing numeric parsing for characters and numbers after Ctrl-V/Ctrl-Q. To distinguish quoted input from regular Tab, store the parsed result as a Native key with a quoting marker in insertion history. Pass the same record into the continuation when lazy loading intervenes. In the last-insert register, convert quoted ASCII digits back to 3-digit decimal. All original 177 and additional 51 conditions matched pinned Vim. In 5 real PTY pairs covering regular input, quoted input, repeat, and binary toggling, saved bytes, exit code, terminal restoration, and input file preservation matched. All 8 dedicated tests and 19 lazy startup load tests passed. Display of quoted special key names remains to be implemented and verified. Record post-integration verification in gates1-status.json.
