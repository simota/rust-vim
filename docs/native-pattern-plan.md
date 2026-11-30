# Search Patterns That Preserve Original Bytes

Keep the overall M0–M5 goals and connect the regular expression inputs needed for raw `+command` and search addresses. Use judgment without asking questions, in keeping with the user's existing instructions. The library implementation and the M3 parent item remain open.

## Rules Established by Observation

`scripts/collect-native-patterns.py` captures 32 cases with the default backend of pinned Big Vim and checks `crates/rv-regex/tests/fixtures/native_pattern_lexing.rs`. These are Native golden results. Root's pattern API still needs to pass them.

- A lone FF consumes one UTF8 ÿ character, and a quoted FF consumes two characters. An FF pattern also consumes ÿ plus a combining character. A regular UTF8 ÿ pattern does not match the same text.
- Noncanonical UTF8 C0 AA cannot be converted to an ordinary `*`. Unquoted, it does not match `**`. Quoted, it matches a single `*`.
- D800, 110000, and 5/6-byte values are accepted as literals, quoted values, and collection members. Quoted values consume two characters. The observations also cover exact mismatches, positive and negative collections, ranges between non-scalar values and out-of-range values, and the presence or absence of combining characters.

In pinned 8.2.3995, peekchr/skipchr in regexp.c and nfa_do_multibyte in regexp_nfa.c use the character value, original UTF8 sequence width, and encoded character width separately. nfa_do_multibyte creates a composing atom if the length of the composing sequence at the original position differs from utf_char2len(c) or if the first character is itself a combining character. It returns to the original position plus that sequence length. For a quoted sequence the original position includes the backslash. Converting to character values alone for the existing str parser would break this observed behavior.

The references are [regexp.c](https://raw.githubusercontent.com/vim/vim/v8.2.3995/src/regexp.c) and [regexp_nfa.c](https://raw.githubusercontent.com/vim/vim/v8.2.3995/src/regexp_nfa.c) from the upstream tag. The captured upstream files and the existing cache also had matching SHA256 values.

## Integration Design

```text
Root/Ex/Engine → rv-regex → rv-core
                         (keep the existing dependency direction)

Original ByteText bytes and storage positions
    → Lexer reads Native character values and original byte ranges [new]
    → AST for literals, composing atoms, and collections [add 31-bit values]
    → Emitter character-value predicate [new]
    → Existing WordNfa/Atom/original-byte Snapshot → original storage range
```

1. Add `Regex::compile_text` and its string-mode counterpart, and retain the existing paths for the str APIs. byte-regex-driver accepts `pattern_bytes` and retains the original `pattern` input. Initial acceptance covers the path from the library entry point through the search result.
2. Track ByteText provenance and original byte positions in the lexer. Use the existing NativeCodepoint to constrain Native character values. Track source position, UTF8 sequence length, and canonical width separately to represent reparsing after quoting and composing atoms. Check ASCII syntax against the original input and retain the existing parser rules for ordinary UTF8.
3. Add AST representations for Native literals and composing atoms, and 31-bit collection members and ranges. The current 2-bit mask for non-scalar collection membership cannot distinguish D800 from D801 or 110000 from 110001. Add value and range predicates and use the existing class generation and case folding for scalar values.
4. Connect exact and range comparisons to the existing Atom guard. Keep invalid Unicode literals out of regex-cursor/fancy-regex. For patterns containing Native values, let the existing coordinator NFA check the actual character values and decide the match, including when the internal program matches more broadly. Preserve the existing ASCII and Unicode fast paths.
5. Connect Native character values and encoded widths to regstart/native_start and lookbehind width. Cover searches after a noncanonical NUL in the acceptance tests, since disabling hints for all Native input could change the search rules there.

## Engine and Ex Integration Order and Failure Paths

```text
ByteText for search input or search addresses
    → Save original bytes in the search register → lex/compile
                                   ├─ Failure → existing search history update rules and original-byte diagnostic
                                   └─ Success → search Snapshot → update cursor/offset

:edit ++option +word filename
    → Unquote original bytes → Load request → FileLoaded
                               ├─ Failure/interrupt → existing cancellation path
                               └─ Success → owned input queue → Ex/Normal
                                                               → continue the outer bar command
```

Engine search history already uses ByteText, but search_address/Regex::compile receive str. Connect the ByteText search entry point and normalization, and retain the str wrapper. Preserve empty-pattern reuse, direction, offset, history on failure, and the original bytes in the search register. Slice the pattern in Ex's RangeSpec from the original source and reconnect it to numeric conversion after address resolution and asynchronous continuation.

E492 for unknown commands with original bytes was connected to MessageLine in cf6b47b. Verify pattern compilation and search failure diagnostics separately. Remove early raw plus rejection after connecting the library, search state, addresses, diagnostics, and execution after load, and after the original state and real PTY comparisons pass. Reuse the existing queue from b667cff for ownership of Load/confirm/Quit/interrupt and the outer bar command.

## Verification and Remaining Work

Map the 32 Native cases to the new Rust entry point with the same inputs and expectations, beginning with failing tests. Compare original bytes, ranges, and captures against the pinned reference and preserve the original regular expression and Ex corpora, assertions, and deadlines. The 32 string-mode cases cover string mode. Also connect the 4 search address cases from the previous turn and the original address, search state, and real PTY cases to cover buffer and search mode. Treat compilation failure separately from no match.

After changing the parser, fuzz regular expressions and Ex for at least 30 minutes each with the latest fixed source and preserve the original corpora. In addition to exercising the existing str parser and assertions, feed invalid UTF8 to the new ByteText entry point and exercise it even when UTF8 conversion fails. Also check the existing standard gates, I/O boundaries, and dependency direction. The original 10 substitution UB cases, the M3 parent item, M4/M5, full CI on the final clone, and the performance targets remain separate unmet requirements. Keep the reference version and backend, preserve original input encodings and corpora, and keep unsupported behavior open. PUA and U+FFFD are unsuitable substitutes.


## Additional Boundaries Confirmed Before Engine Integration (a6cfde2)

The 32 fixed cases from the library entry point through the driver passed acceptance at 639787e. The 18 Native observations for the next integration are in /tmp/rust-vim-engine-search-a6cfde2/observations.json. They distinguish n from the search register, Normal mode search input, and search addresses for the same 6 value groups (FF, UTF8 ÿ, D800, 110000, 5-byte, and 6-byte). Native moved to the target line in every case. FF from the register or an address left the original FF in the search register, while FF from Normal mode input stored UTF8 ÿ. The 12 comparisons for Normal mode and addresses in current Root yielded 3 matches, including Unicode controls, and 9 mismatches. These counts describe the pre-implementation baseline.

search_pattern/search_slot_pattern and command_line already use ByteText, but input.rs passes as_str when confirming a search, and normalization and compilation in search.rs reduce it to str. SearchHighlightRequest.pattern, IncSearchRequest.previous_pattern, and the saved search for repeat also use String. Changing only the compile call leaves the original bytes lost for input, preview, and dot repeat, so align ownership at the following boundaries.

```text
command_line: ByteText → normalized ByteText → search_pattern / slot → compile_text
                              ├→ saved search input: ByteText → Native key replay for dot
                              └→ highlight/preview request: ByteText → worker → compile_text
Ex-owned source → original pattern slice: ByteText → search_address_text → same search state
                                                     └ failure → MessageLine with original bytes
```

- Keep the original str functions in Engine as wrappers and provide ByteText entry points for setting the pattern, resolving search addresses, and normalization. Unquote backward searches and handle offsets and chained searches using slices of the original source. Avoid reconstructing ByteText from a String of proxy characters. Preserve the rules for empty-pattern reuse, register updates on failure, direction, count, wrap, and offset.
- Connect compilation for search confirmation, n/N, and highlighting and preview to compile_text. Use ByteText for request pattern/previous_pattern and cache identity. Keeping a separate display String alongside the original ByteText could let them diverge. Preserve checks for version, shared text, IDs, cancellation, late or duplicate results, and Visual mode ranges, and keep worker errors from overwriting ordinary messages.
- Store saved operator search input as ByteText and connect it to the existing key decoder that reads Native character values. Avoid converting the saved search to proxy keys with chars(). Verify dot repeat of changes involving a search, macro replay, and replay of numeric and physical input separately.
- Associate the existing RangeSpec with the original source in Ex and pass a ByteText slice for the search pattern to address resolution. This work requires more than removing the raw prefix guard. MessageLine for failures that include the pattern, such as E486, retains the original bytes and display. Check that the returned Err displays the same text and the existing asynchronous continuation still works.

Connect and verify Engine search state, input, requests, and replay first. Then integrate Ex addresses and diagnostics and remove the raw plus guard. At each stage retain differential tests and real PTY comparisons for search, addresses, highlighting, preview, Normal mode, and dot repeat. The 18 successful observations cover successful searches. Capture no-match and compile failures and empty-pattern reuse from pinned Native as well, and verify failure behavior, history, offsets, and late results. The M3 parent item, the original 10 substitution UB cases, M4-M5, final full CI, and performance remain open.

## Preliminary Ex Address Comparison and Diagnostic Ownership (919400c Working Tree)

While the final Engine comparison ran with product source and executables fixed, independent Native observations established the next Ex requirements. The 6 failure observations in /tmp/rust-vim-ex-address-919400c/observations.json show that FF/D801 remain as original bytes in the search register and E486 even when the search fails. With `\?missing` after D801, a forward address preserves the backslash and a backward address removes it. Formatting E486 directly from the original RangeSpec.pattern would produce the wrong result. Build the diagnostic from the resolved search register, including when the empty pattern reuses it.

baseline.json in the same directory contains 50 cases in total from 6 character value groups × forward/backward × movement/print/delete/search failure, plus 2 quoting failures. The current fixed Engine working tree matched 6 cases and differed in 44. Differences appeared in the cursor, search register, failure diagnostics, and bytes saved after delete. These are pre-implementation comparisons for Ex address integration. The original source and before/after SHAs for the reference and driver matched. Full successful print output and wrap display need separate verification.

The integration points are lookup, the resolve functions, and evaluate in rv-ex/src/address.rs and their callers in executor/line_operation/line_transfer/global/substitute. Pass a reference to the owned source into the existing private address functions and use text_part to recover ByteText at the parsed pattern's borrowed position. Use backward normalization and the Engine text API. Leave conversion to numeric addresses after success and the semicolon current-line and search_offset updates to existing range handling. Keep the same source for the line_transfer destination, which is parsed from the original command.arguments.

```text
Owned source ──parse──> borrowed position of RangeSpec.pattern
   └─slice─────────> ByteText → backward normalization → Engine address search
                                               ├ success → existing range evaluation/numeric conversion
                                               └ failure → original bytes of resolved register
                                                       ↓ E486 MessageLine
                         Combine inherited context / bare address / command validation
                                                       ↓ original bytes, display, and Err agree
```

The raw prefix guard allows raw bytes only within the parsed search pattern. Command names, marks, and unknown suffixes retain their restrictions. The argument guard checks the actual argument range so raw bytes in addresses do not reject safe operations such as print/delete. When allowing another producer, such as a destination address, require raw bytes to stay inside its parsed range. Keep rejecting raw global/substitute patterns and replacements and raw plus until each is connected.

Build E486 from the original bytes once as a MessageLine and use the existing original-byte display function for display. Reporting the same error again from a String in the inherited context and bare jump inspect_err would lose the original bytes, so retain the existing typed message when it matches. report_command_error also uses the original bytes and display attached to the message and preserves the existing rules for combining wrap and earlier reports. Cover suppression of bar continuation after failure, empty-search history reuse, wrapscan, range/bang validation, and deferred Load/confirmation/global contexts in regression tests.

Keep Ex changes out of the Engine source until the final 11 Engine suites pass acceptance. Start with failing Ex Rust regressions and pinned Native comparisons, then accept the changes after those pass along with the related address, range, file, and real PTY suites and the standard gates. The M3 parent item, the 10 substitution UB cases, and M4/M5 remain open.

The 6 Native cases in /tmp/rust-vim-ex-address-919400c/priority.json also establish Ex failure precedence. Address search runs before unknown-command reporting. A miss gives E486 with the original D801 and a hit gives E492 with the entire original `/D800/bogus`. delete! likewise reports a search miss first and gives E477 only on a hit. Commands that disallow ranges, such as set, return E481 without searching and leave the search register empty. Address resolution before a parse error (messages=false) must therefore convert search failures to Native E486. Adding the typed diagnostic to the existing messages/inherited branches alone would leave this path returning the generic Japanese error. E477 in v:exception included the original command suffix, so compare the caught exception and screen message separately against existing command validation diagnostics.

## Isolating 6-Byte E486 Output and Background Cells

In the first run of the new 12 PTY cases, D800/110000 and successful 6-byte searches matched. Only post/acknowledged differed in the 2 failed 6-byte search cases. Native leaves the 'u' from the preceding forward wrap and the 'g' from the preceding backward wrap in the cell after the error prefix. Its legacy output advances the logical position without replacing the physical cell. Diagnostic bytes, text cursor, subsequent input, saved contents, exit, and terminal restoration matched. The original 1173 source files, 8 actual runtime executables, and the run of 12 cases with failures were saved to first-source/first-runtime/native-address-pty-red.json.

Added a pure CommandLineEcho::message_display that reuses NativeScreen. It renders the logical bytes from the option/message formatter, after converting control characters for display, onto the background from the preceding wrap and builds display from the resulting physical cells. MessageLine receives that display separately from the original diagnostic bytes, so background characters stay out of the byte record.

```text
Original pattern → resolved register → original E486 bytes ───────────→ MessageLine.bytes/text
                                    └ logical bytes for display
                                      ↓
                    Wrap background → existing NativeScreen → physical cells → MessageLine.display
```

The 9 new tests, including the same initially failing unit test, passed. Standard gates3 passed with 2351 Rust tests, 0 failed, 0 ignored, and exit 0 for all 10 commands. The same 74 native2 inputs and 12 PTY cases all passed. Stage acceptance is pending while the full 12 existing suites, including range/bang, are running. Raw plus/global/substitute/print, the 10 substitution UB cases, and M3 overall remain open.

## Remaining Pattern Owners After Address Integration (Read-Only Inspection)

rv-ex/src/global.rs already passes the original-byte body as a slice and still guards the pattern against raw bytes. execute_global_text in rv-engine/src/ex_global.rs takes ByteText for the body and str for the pattern. For an empty pattern it reduces the search register to as_str. Editor.substitute_pattern, shared by global and substitution, uses String. compile_substitution in rv-engine/src/substitute.rs likewise passes search slots and the search register through as_str before compile. Empty patterns in g/s still need their own integration after address searches.

In the next producer integration, store the shared substitute_pattern as ByteText and migrate the global and substitution pattern entry points, reuse, and compilation together. Retain existing str APIs as wrappers. Connect original bytes to global reports for no matching lines and all lines matching and to substitution failure diagnostics that include the pattern. Replacement literals and source have separate String owners. Raw replacement strings stay guarded during the pattern migration. Capture Native output rules for literals and captures with noncanonical encodings before connecting replacements and keep the original 10 substitution UB cases open. This stage covers inspection and planning and leaves the product's global/substitute guard and raw plus behavior intact.

## Shared Diagnostic Formatter for Global and Substitution

Calling the Ex formatter from Engine global/substitute would reverse the existing dependency direction. Move the Native character-value decoder, display conversion, and set error formatting with its 1025-byte limit from rv-ex/src/options.rs to rv-engine/src/native_message.rs with their bodies intact. Engine exposes format_native_message for bytes and format_native_error for ByteText. Keep the original Ex functions as OsStr→bytes wrappers. This adds zero I/O or state.

This structural change preserves pattern and replacement ownership types, global/substitute guards, raw plus behavior, and display rules. option_bytes passed before the move, and option_bytes/string_display/errors/output passed after it. The predicted result is that all existing fields for Native raw options, completion, diagnostics, and search addresses remain identical. Run the standard gates and relevant comparisons with fixed source and runtime before committing separately, then connect ByteText patterns.

## Global and Substitution Pattern Implementation Steps (Baseline 8fdf8f0)

Of the 36 successful cases captured from pinned Native, 30 differ in current Root. Another 18 cases for missing matches, all lines matching, and substitution failures, and 6 real PTY cases were also captured. After correcting the slice type for compilation, all 4 new native_pattern_users tests failed due to the existing guards and conversion of reused empty searches to String. The scope is shared substitute_pattern, explicit global/substitution patterns, empty-pattern reuse, shared slots, compile_text, and diagnostics containing patterns. Replacement, raw plus, filename substitution, and the original 10 substitution UB cases remain outside this stage's acceptance.

Wrap existing str APIs and pass ByteText sliced from the original source to the typed entry points. Allow raw bytes only inside the parsed pattern in substitution arguments and keep rejecting them in replacement, flags, and delimiter. Keep the converted logical bytes for global information separate from the original bytes for substitution E486, and retain MessageLine when combining it with earlier messages. The prediction is that the 4 tests above, the same 36 successful Native cases, 18 diagnostics, and 6 PTY cases match and existing global, substitution, address, and configuration regression results stay the same. Freeze all executables after the standard gates for comparison. Unverified interactions remain open under M3.

Also compare reuse through :& for the substitution slot, :~ for the most recent value, :s\/ for a search slot distinct from the explicit substitution, and empty search in a substitution inside a global body, each across the 6 value groups. Keep the original 36 successful cases for a total of 60 success and 18 diagnostic cases (78 in all). The original 36 have evidence of failure before implementation, and the additional 24 use pinned Native as the oracle. Keep the existing slot/last_idx rules.

All 78 cases matched, but in 3 of the new 12 PTY cases the completed command echo remained after a global delete. The first directory preserves the 0 before/after differences across 1177 source files, 41 actual runtime executables, and 2 helpers, as well as all failures. ASCII controls show the same difference only for global and direct delete. normal/set/yank/copy/move leave the echo in both Native and Root. Clear the completed echo at the existing successful Ex delete entry point to keep other global line changes unaffected. Preserve the echo before a readonly wait and clear it in the same branch that records marks for a successful deletion. Keep the initial failing unit test and the set/copy/yank counterexamples. The prediction is that the original 12 PTY cases and the new delete unit test pass and the original readonly Ex line-editing observations remain the same.

## Ownership Boundaries for the Next Replacement Integration (Pending Implementation)

Collected 84 cases for literals, quoting, case conversion, newlines, history, and captures across 6 ordinary value groups and 6 noncanonical encoding groups in pinned Native. The current pinned ex-driver matched 7 Unicode controls and differed in 77 raw cases. Original source and executable hashes and attributes matched before and after, and /tmp/rust-vim-native-replacements-8fdf8f0/root-baseline.json preserves the comparison. A separate 6 PTY cases for numeric quoting were captured through the confirmation prompt, y answer, and save. Numeric input for xFF/u00ff displays Unicode ÿ in the prompt in both cases. Programmatic raw FF still needs a confirmation prompt check.

Next, keep PreviousSubstitute.replacement, previous_replacement, and literals in Replacement.source/parts in ByteText and pass original bytes to tilde expansion. Retain the existing str entry point and filename string mode as wrappers. Native quoting emits the first byte of the original unit as a character and consumes the whole unit. Quoted D800 becomes í, and a literal overlong A is re-encoded to ASCII A, so copying original bytes verbatim in all cases would be incorrect.

case::State uses raw_utf8_at only for captures. Literals also need Native character values re-encoded, but newline/CR/backslash/0 and case controls follow different paths in captures and literals. Capture more cases for noncanonical encodings of control values and 0 before choosing an approach, and avoid a blanket change to existing capture/string substitution behavior such as the 2890 cases. The 2 places that format Replacement.source for confirmation, readonly, and startup prompts also own display. Preserve the guard until display can handle original bytes without simply showing ByteText.as_str. The original 10 substitution UB cases and the M3 parent item remain unresolved.
