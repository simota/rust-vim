# Plan to connect original-byte replacement strings (revision 2)

Covers M3 replacement strings, substitution history, and confirmation display. Leave product source/runtime intact until the current 17 global/search expression comparison groups finish and an acceptance commit is made. Decide without asking using observations from reference Big Vim 8.2.3995. This phase excludes raw arguments in filename string mode, raw plus, the original substitution UB10, and completion of the M3 parent/M4/M5.

## Executed baselines used for decisions

/tmp/rust-vim-native-replacements-8fdf8f0 preserves 36 Native categories × 7 syntaxes = 252 conditions, plus original source/command/saved bytes/cursor/search register. The same current ex-driver matched 14 Unicode controls and differed in 238 raw cases. The regular 84-condition record also retains 7 matches and 77 mismatches. Both preserve source/reference/driver hashes and attributes. Implementation remains pending.

- Literal FF reencodes to UTF8 ÿ. Quoted D800 becomes í from original leading ED and consumes the whole original unit.
- Overlong 0 ends replacement expansion, overlong LF becomes an in-line NUL, and overlong CR becomes a line break. Overlong backslash also affects final unquoting and changes subsequent captures or line breaks.
- Overlong U+0345 after `A` remains in its original 3 bytes. A leading overlong U+0345 alone reencodes to regular UTF8 and case-converts to Ι. This counterexample rules out uniformly reencoding every scalar.
- Distinguish overlong U+0345 after invalid standalone FF from the same mark after canonical UTF8 ÿ. In the former case the following unit reencodes as a separate base character. In the latter the combining part retains original bytes. The raw continuation of Arabic lam/alef is also retained.
- In 8 programmatic confirmation PTYs, FF prompts show `<ff>`, D800 shows `<d800>`, and overlong 0 shows `^@`. 5/6-byte values retain original command background characters and cursor. The 6 numeric quoting PTYs and register input follow different paths. Keep input-path conversion separate from replacement-renderer conversion.

## Chosen ownership and entry points

Use existing ByteText. A String sidecar would require independent synchronization for PreviousSubstitute/previous_replacement/tilde/confirmation. Full parse-time canonicalization would lose the distinction between a quoted leading byte and following combining bytes. Add no persistent format, dependency crate, or thread boundary.

1. Move PreviousSubstitute.replacement, Replacement.source, and ReplacementPart::Literal in `substitute.rs:22`, and previous_replacement in `lib.rs:555`, to ByteText. Retain original public str APIs and filename compile_mode as wrappers. Keep substitute_text with only a typed pattern and add substitute_bytes/without_lines_bytes and prepare_substitute_text, taking both pattern and replacement. Private compile accepts original ByteText.
2. Tilde expansion uses push_text with original ByteText and keeps the original slice for a Native unit after backslash. Compile a quote as new Quoted(ByteText) retaining original base character/combining range, without mixing converted characters into Literal. During rendering, emit the leading byte of the original unit as a character and append the original combining slice unchanged. Consume the complete base unit in raw_utf8_at. Keep the order of regular scalar/numeric capture/existing escape/expression substitution rejection.
3. Keep the capture path at `case.rs:75` intact. In the literal-only path, use existing native_string_step at `substitute.rs:195` to reencode/case-convert only the base and copy original following combining/Arabic joining slices. Emit raw UTF8 control values directly to existing finish, and use existing write_quoted for control values produced by regular escapes. Mixing them breaks overlong CR/LF/0/backslash.
4. Separate prompts at `confirm.rs:79,723` into original source bytes, display, and physical cursor. Feed the full prompt to the shared formatter to avoid adding an extra space by displaying a leading combining character as a standalone source. Reuse pure existing CommandLineEcho/NativeScreen rendering for legacy background and cursor. Preserve existing middle truncation and canonical input ownership for regular, readonly, startup, and long prompts.
5. After Engine Native252 and existing capture/string-mode checks pass, pass the Ex replacement to prepare/execution as a slice of original source. Allow raw bytes only within parsed pattern/replacement and retain rejection for unconnected raw delimiter/flags/count and similar fields. Move the same replacement input from the current raw rejection test to a positive regression with Native saved bytes, keeping flags rejection.

## Sequence and acceptance

① Engine types, expansion, and literal path plus 252 preliminary red golden cases → ② Prompts and old str/string-mode/readonly/canonical regressions → ③ Ex entry and same 252 comparisons plus physical input/continuation/undo → ④ Standard fmt/clippy/all tests/builds with and without extensions → ⑤ Native comparisons with source/all executables pinned and evidence saved → ⑥ Docs and commit.

Keep the Ex raw guard during ①–②. Before allowing raw replacement in ③, verify at runtime that ByteText reaches confirmation, readonly, and asynchronous resumption. Failure and Ctrl-C use original input queue and Typed response handling without moving subsequent Ex to a separate queue.

Predicted matches are saved bytes/cursor/search register for original Native252, confirmation screens/physical cursor, post-answer and subsequent operations, actual saves, exit, and TTY. Existing substitution963/quoting465/confirmation480/Native UTF8 2890 and related PTY cases should remain unchanged. The largest unproven point is whether existing helpers alone can represent literal unit boundaries and physical prompt projection through all input paths. Use ① golden and ② Native screen comparisons to falsify the assumption. Isolate any difference before removing the guard.

#TODO(agent): UNVERIFIED — Pre-implementation plan. Acceptance is pending for programmatic/numeric/register confirmation differences and long legacy prompts. This plan does not establish raw replacement guard removal or M3 completion. Revisit on counterexamples to Native252 and confirmation PTY.

## Revision 2 counterexamples and minimal probe

Running the first proposal in an independent Rust program under /tmp without touching Root produced 4 differences in the 150 preliminary conditions before the 180 Native252 literal/quoting/case conversion/newline cases. It incorrectly attached raw U+0345 after quoted FF/C3 and lost original Arabic joining after quoted lam. Regrouping solely by converted characters caused both. Quoted must retain original unit grouping.

The second version adding Quoted(ByteText) matched output bytes in all 180 cases, the original 150 plus 30 escape/combining cases. A mistaken probe that read the 252 input lines while generation was ongoing was saved separately with partial results for 100 lines and a JSON read failure. We reran 180 after verifying all hashes and the 252-line count in completed data. This probes literal conversion only, separate from Engine/Ex/cursor/history/confirmation/actual save acceptance. It read existing Core/table and wrote executables to /tmp without changing Root source/target.

All saves/TTY were captured in the 8 programmatic confirmation cases. In the first 7 register-input cases, we confirmed FF → Unicode ÿ and prompt cursor differences for 5/6-byte values. The 8th case, overlong 0, contradicted the prediction. Further observation confirmed that register input inserts an in-line NUL, unlike raw source C080, which yields no replacement output. Keep the actual original source in each fixture without compensating for input conversion in the raw renderer. The UTF8 restriction on configuration files comes from design.md and remains in force for raw input.


## Additional confirmation display diagnosis (revision 3)

Engine text252 passed, but the preliminary confirmation test kept overlong A logical bytes as C181 versus Native 41. Screen output requires canonical reencoding and is a separate consumer from original slice retention in replacement text. In Native question alias8, lam plus raw alef shapes to FEFB. Retain original-byte ownership and scan Native units only when building the prompt, converting them to canonical screen values and Arabic presentation forms.

```text
Original replacement ─┬─Text renderer → Preserve original quote grouping/combining slice
               └─Full caption → Screen unit and combining sequence → Arabic form/UTF8 reencoding
                                  ↓                      ↓
                       Preserve invalid-byte run boundaries    Logical message bytes
                                  ↓
                        NativeScreen cache with attributes → Physical cells/cursor
Answer → Clear prompt as in gotocmdline → Next candidate → Next prompt
```

Vim v8.2.3995 ex_cmds.c:4302 emits prefix/source/suffix in one smsg_attr. Keep the full caption after rejecting the separate-call hypothesis. Preserve translation run boundaries in message.c and glyph/attribute cache in screen.c. Revert the always-draw Stream proposal and include message attributes in cells. Restore cached behavior for existing E486 message_display. Clear answered prompts as in Vim gotocmdline(TRUE), distinguishing initial cursor33/remaining u from second cursor32/no residue even for the same 5-byte prompt.

References (public upstream, read only) are https://github.com/vim/vim/blob/v8.2.3995/src/ex_cmds.c and message.c / screen.c / mbyte.c / arabic.c at the same tag. Generate numeric Unicode presentation form tables from UnicodeData decomposition values and limit them to Vim's affected characters and joining conditions. Add no dependency.

Prediction: screen-only shaping resolves the lam/alef byte difference in question-alias-red.log and passes bytes/cells/cursor/post-answer text in the 8 new and 8 existing prompts. In repeat-question's 3 Native conditions, failing to clear the prompt changes the second five cells/cursor, and clearing on answer matches all. Long prompts, readonly, startup, actual Main comparisons, and Ex guard removal remain UNVERIFIED.


### Arabic projection in the text consumer (follow-up)

Reference Vim text9 and startup3 showed that Arabic glyph selection is required for text as well as prompts. Keep save/search ByteText and connect arabic_display, which reads adjacent values through original Line native_character/native_previous_byte/native_next_byte, to existing shaping tables. TextMetrics and View share the projection, combining only adjacent lam/alef into 1 cell. An intervening mark yields separate forms. A mark after a ligature is consumed as in Native. Project the zero-cell alef cursor onto the preceding ligature cell. Do not apply general message control translation/canonicalization to text wholesale.

Verification: Native9 text golden and 9 separately captured end cursors passed, as did all screens/save/TTY for actual Main startup Arabic3/numeric6. Permanent PTY22/startup39 and standard gates await execution after the additions. Unshaped text from initial runtime3, all source, and executables are preserved in third-runtime.
