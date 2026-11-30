# modifiable/ma implementation plan (v2 preflight)

Status is PARTIAL. Complete the final modified comparison, preservation, and commit before changing product source. Follow the user's work instructions and make decisions from pinned Vim 8.2.3995 observations without asking questions. The M3 parent, M4–M5, and release criteria retain their full scope.

## Question and evidence

The question is which existing entry points should return E21 before text, register, undo, or I/O side effects begin. Rejecting every Core Transaction would also block history traversal that Native allows. The product base commit is 04627b6.

- native1 covered 146 states in 17 sequences. native2 explicitly positioned the cursor at the start and covered 201 states in 23 sequences. We recorded text, scope, ma/modified, format, registers, marks, undo/save, diagnostics, and child launch. Original file bytes were retained, and pinned Native/helper were cross-checked and preserved before and after.
- native-pty1 covered 6 conditions: rejected Insert, rejected undo, permitted history traversal, read without launching the child, global inheritance by a new buffer, and saving a copy when edits are disabled. All exited 0, preserved original files, and restored termios.
- native-pty2 also observed mode/cursor via timer in 5 Visual d/c/p/>/y conditions. d/c/> returned to Normal after rejection, p stayed in Visual, and y was allowed and returned to Normal. p/> are supplemental observations outside the current parser and agreed Visual MVP. Add a separate regression for implemented Visual lowercase.
- native-pty3 covered 2 conditions, changing the option via timer during Insert or while a read child ran. Insert remained active even with ma=false. The read callback first ran after read was applied. This does not establish that a setting interrupted read in Native.
- native-pty4 verified E21 with a single X input without Esc, with text unchanged and mode=i preserved. Esc returned to Normal, with exit 0 and restored termios. The preceding 2 conditions are separate from this evidence for single input.

## Design

Add the Buffer Bool modifiable/ma (default true) to Registry. Reuse the option mechanism for current/global values, alias/toggle/default/<, and inheritance by new buffers. Core and Snapshot do not gain UI options.

Add `pub fn ensure_modifiable(&self) -> Result<(), String>` to Editor. Read the current buffer's Bool and return the fixed E21 diagnostic when false. Store edit permission only in existing buffer_options. Use existing MessageLine for message ownership in Normal and Ex reporting for diagnostics with original command bytes. Early Ex checks and checks at public Engine entry points share this API and do not maintain separate permission state.

| Entry point | Check location and order |
| --- | --- |
| Normal i/a/I/A/o/O, u/Ctrl-R | In execute_normal_command in input.rs before begin_change/readonly warnings. Insert and undo return E21 even with empty text |
| Delete/Change/case, put, join | Resolved operations in operator.rs, normal_case.rs, normal_join.rs, and put.rs. Preserve Native no-ops for J on the last line, logical-empty x/dd/r, and ~ with no character. x/dd on an existing LF-only file and gUU/gu in an empty buffer produce E21. Check before register/mark/undo/readonly effects. For put, E21 takes precedence over an empty register |
| Visual d/c and implemented case changes | Reject in visual.rs while preserving selection finalization and the starting cursor. Allow yank and motion. Rejected operations do not enter Insert |
| Editing while already in Insert | Allow Esc/arrow and similar keys. Check in insert_key before restarting undo/recording after an arrow, and in insert_key_with_policy after range resolution and before text changes. Stay in Insert after E21 and keep rejected keys out of the insertion record |
| Ex delete/copy/move/read and range filter | In executor.rs after detecting the command, before final range validation, filename resolution, or I/O. Also check public Engine line_operation/line_transfer/loading/shell entry points to prevent side effects from direct calls |
| Regular Ex undo | In the regular undo entry point in undo.rs before readonly warnings. Permit undo by absolute number, earlier/later, and g-/g+ as Native does |
| substitute | Check in compile_substitution after prepare_substitute_text, before saving the pattern/search and compiling regex. Save replacement and flags even on rejection and retain the previous pattern. Allow n. The special substitute_join still saves the pattern and checks in run_prepared_substitute_join after the count<2 no-op and before readonly/undo. Check the body of global and allow global itself |
| ff/fenc setter | Before Local/Both updates and before normalizing names or validating values. Return E21 even for the same value. Allow Global updates and queries. Allow eol/bin/mod settings |

Keep ownership of already started I/O with the request ID. A new ma setting alone does not cancel it. Reject read/filter before starting I/O. Pending readonly approval precedes I/O, so recheck when existing resume paths return to the operation entry point. Pin input and delayed response cases in Engine tests and consult only the same buffer's flag.

## Preliminary failures and acceptance

1. Establish preliminary failures for getters/setters missing from Registry, Normal/Ex/Insert, undo exceptions, metadata, Visual, and prevention of read/filter child launch. Bring the implemented MVP from the original Native records into permanent differential coverage and retain prefix and empty/noeol/new-file cases.
2. Through public Engine APIs as well as through the UI, verify that no Effect is issued and undo/register/mark/body are unchanged. Include controls allowing count-only substitute and history traversal.
3. Pass standard checks, pinned Native comparisons, and real PTY, and run regressions for existing modified392/PTY7, readonly, undo, read/filter, and format/codec. Exclude unsupported Native supplemental commands from match counts.
4. Audit source/runtime/helper for changes and preserve all evidence before acceptance. Leave the M3 parent and overall goal open.

Falsification conditions include blocking yank/history traversal/count-only, changing a register/undo/child before E21, issuing the readonly warning before E21, changing mode when rejecting input in Insert, sharing a flag between ma and readonly or modified, or losing original bytes on rejection. If any occurs, reexamine entry points and continuation ownership before adding localized conditions.


## Boundaries resolved in v2

In 38/21/21/17 states in native3/4/5/6, we confirmed that ff! returns E488 and noff returns E474 before E21, while setting ff to the same value or using ff& returns E21. Keep Ex word syntax checks and check before typed setter ff/fenc value validation.

For regular substitution, undo an existing A→B, reject B→Z with edits disabled, then reenable edits and run %s to get A→Z. Only replacement updates, and pattern=A is preserved. A first rejection alone does not establish a pattern to reuse. Special %s/\n// saves the pattern before rejection and succeeds without E21 in a 1-line or empty buffer. Keep their guards in separate locations.

Core/UndoTree, Buffer logical-empty, and text revision are unchanged. Existing read/filter responses after I/O starts are owned by their request IDs. Pending readonly approval resumes through the original operation entry point check. This order follows existing request ownership. The Native timer setting during read was not reproduced.

Keep Native supplemental R/Visual p/Visual shift/unimplemented Ex observations out of acceptance counts for the current MVP. Implement rejection for operations in the existing parser without adding editing commands. Continue all remaining M3 work separately.


## Additional Ex ordering checks with Native7 (before implementation)

In 22 new states we confirmed that search address lookup precedes E21, numeric boundaries and reversed-range confirmation follow E21, and delete! returns E21 before E477. In filter, bounds E16 precedes E21, and E21 for a reversed range occurs before text changes. Unlike regular undo, 0undo/1undo are allowed as absolute numbers. Review the Ex guard against existing address evaluation, original-byte diagnostics, and bar stopping before implementation. Keep the v2 preflight HTML as a snapshot from that time. The additional Ex boundaries still require implementation and verification.


## Follow-up diagnosis from the 825-condition comparison

- batch1 had 67 mismatches out of 825 conditions, with all source/runtime unchanged and the failure preserved. Of those, 42 were string option diagnostics collapsing E21 to E474, 12 operation marks for rejected put, 6 E33 after a rejected first substitution, 3 E32 for unnamed edit!, 2 Ex-mode reload cursor, and 2 marks for read into empty text. Correct them while retaining all conditions and fields.
- The earlier rule to check before register/mark/undo has an exception for put marks. Native's rejected put sets both operation marks to the current cursor and leaves text/registers/undo intact. The new Engine regression went from red to green.
- Native8/9 regular try/execute/catch confirmed E21 with the full original command including bars/comments/trailing whitespace, and E493 for reversed filter. silent! handles reversed ranges differently and is excluded from evidence for regular execution.
- native-pty6/7 failed to reach expected read-empty text and were preserved. After the same failure twice, we switched from observation to diagnosis. pty8 (timer) and pty9 (explicit callback) both recorded ['','XYZ'] after read and marks at line 2. The difference from batch text XYZ remains unresolved. Do not change Root insertion semantics on a guess. Both reloads confirmed cursor line 1.

- The bundled vim-8.2.3995 source (/tmp/rust-vim-reference.tar.gz) explained the read execution mode difference. ex_read near ex_docmd.c:7270 removes the remaining empty line only for empty && exmode_active (Historically ex does this but vi doesn't). All 4 pty10 conditions (direct read, after rejection, after query, and missing) gave ['', 'XYZ']/cursor2/operation mark2 in Normal mode. Switch batch from -es to regular --not-a-term and preserve all 825 conditions and fields. The product also preserves the existing empty line for Normal-mode read. The preliminary unit's missing meta came from an empty-file fixture, so specify len4 (red1 preserved). Save the Ex-mode-based mark-only regression in red2, then add a red test for Normal-mode text/cursor/marks/change marks before implementing. No Core changes.

- runtime1 matched all original 825 Normal-mode conditions. After matching Normal/Visual/history, PTY found that a typed read diagnostic included a script suffix. Use the existing typed/script distinction to choose the suffix, with the regression going from red to green. runtime2 matched through read-child. Native typed filter E21 requires Enter confirmation, so make the same wait explicit in the helper. A preliminary unit test reproduced the missing confirmation in the product. Use existing HistoryOutput only in Replace/interactive/nonsilent cases. Preserve the 825 script diagnostics, asynchronous requests, and readonly behavior. Each failure was fixed after all source/runtime was saved.


## Additional undo address audit (isolated fix during Root comparison)

- During Root runtime4, we compared the same pinned Native/Root ex-driver in 23/68/94/112 conditions. OTHER mark/search addresses return E16 before lookup, reversed order gives E493 or a Typed prompt after the bang check, and 2 or more addresses still mean regular undo even with a count argument. Single prefixes 0–4 are history numbers even if they exceed the line count. Keep them out of simple line range validation. Evidence is Native ex_docmd.c get_address/invalid_range/EX_COUNT/ex_undo.
- Set up /tmp/rust-vim-undo-prefix-f8a8c01 as a local worktree and copied Root's pinned 1285 Source inputs with matching bytes/attributes. Source/runtime in the Root comparison are untouched. The 7 new regressions cover mark/search, multiple addresses+count, reversed-order source diagnostics, Typed y/n, negative addresses, and count syntax. Each red result was preserved, and all passed with the existing 12 Ex ma tests.
- The preliminary strict comparison for 94 conditions pinned and preserved 14 differences (insufficient E488 diagnostics and accepting +1 as usize). Checking the leading ASCII digit and trailing arguments fixed them. E488 reports the command after bar/comment separation, while E493/E16 numeric range errors report the whole command before separation, using shared reporting that preserves ByteText original bytes. Full diagnostics/text/cursor/search/seq matched in all 112 conditions.
- In a real terminal, reversed undo with y executes regular undo and the following set nu, then requests Enter confirmation. n executes neither and returns to the normal screen. PTY11 failed because the helper could not handle ACK after y. PTY12 failed because it assumed ACK for n. Both retained Raw/screens/Source. PTY13 split the branches and passed the same 2 conditions.
- The isolated version is pending integration into Root. After the 27 Root groups finish and are preserved, integrate only the patch, then run standard gates and relevant Native checks on the latest Source before accepting the ma child item. Keep the M3 parent/other MVP/M4/M5 open.


## Post-integration diagnosis and ongoing verification

- Permanent undo-prefix134 preserves all original 118 comparison fields in reversible byte sequences and adds 16 raw conditions. The raw16 preliminary comparison had 12 differences due to generic raw argument rejection. Explicitly validate ASCII count bytes for undo and return E488 with original bytes. Keep existing command_bang undo! input/stop/text assertions and strengthen the expected value to the full Source suffix returned by pinned Native. Observed fields also matched for 16 additional global/normal conditions (supplemental observations).
- Root runtime4 ended incomplete after 10 successes. We confirmed no next group log, 0 source/runtime/helper differences, complete preservation, and process exit. We suspect stdout disconnected after the parent tool connection was lost, but could not recover original stderr and cannot confirm the cause. Move stdout/stderr to regular files and pipeline2 to a new session, then run all 28 groups (original 27 plus undo-prefix) on the latest Source. The completed 10 groups do not count as 27 successes.
- After Root integration, we added 4 pairs for reversed undo y/n × ma on/off to Main12 and first detected missing Enter confirmation after y. A simple footer cannot retain Native's question and completion history, so carry the question into HistoryReport.before and give that report its own background snapshot. Retain ownership for late formatter responses. On failure, cancel the following bar and ACK the question and diagnostic. Core/UndoTree are unchanged. The 2 new tests went red to green for immediate and delayed success/failure.
- Engine/Ex passed 1613 tests and all 3 groups (ma825/undo-prefix134/Main12) passed in Root. The original runtime5 failure was preserved. All 1328 saved runtime6 inputs matched on reread. Acceptance and commit of ma as a whole await completion and preservation of the latest 10 standard checks and 28 groups.
