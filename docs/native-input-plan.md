# Original-byte Ex Normal input (work in progress)

The goal is to pass original-byte `+command` into existing Ex processing, decode Normal bodies into Native character values, and preserve them through insertion, replacement, and replay. The overall M0–M5 goal and M3 parent completion criteria retain their scope.

In 18 Native observations in `/tmp/rust-vim-raw-plus-1dd9d7f`, set kept original bytes, while Normal insertion and r converted FF to C3BF and overlong slash to slash, and preserved surrogates, values above the Unicode limit, and 5-byte values. Only the 2 UTF8 controls matched in the current driver's 12 observations.

These exceed what `Key::Char(char)` and `Command::Replace.replacement: char` (rv-engine lib.rs/parser.rs), and the str in `execute_normal_text` (ex_normal.rs), can represent. Converting the body to String or substituting U+FFFD differs from Native.

Add `NativeCodepoint` to Core with range 0–0x7fffffff. Share validation and encoding with existing `ByteText::from_native_codepoint`. Retain regular char keys, add nonscalar keys, and connect replacement character values to the same type. Unchecked u32 would allow out-of-range values. An insertion-only workaround would miss the 6 r observations.

Flow: Ex ByteText → plus-word unquoting → original bytes for set and similar commands / decode to Native character values for Normal → owned input queue → insertion/replacement → Buffer::apply and recording/replay. Existing plus continuation owns I/O completion, cancellation, and outer bars.

The connected scope and remaining boundaries are recorded below.

Core character values and shared existing ByteText conversion were accepted in 31a1942. The next connection implemented keys, insertion, r, dot repeat, macro recording/string replay, and the Ex Normal ByteText entry point. Normal decodes legacy UTF8 to characters, while regular set and similar commands retain original bytes. Existing str entry points remain compatibility wrappers.

Completion candidates for mappings containing nonscalar keys also retain ByteText. Listing translation, unlike completion, follows Native mb_unescape (src/mbyte.c)'s 4-byte limit and str2special (src/message.c)'s fallback. We saved actual Native listing bytes and completion candidates for D800/110000/200000/7fffffff and mapped them to regressions with mappings set via the Engine API. This acceptance does not extend Ex numeric key definitions themselves to every range.

The 10 standard commands passed with 2326 Rust tests, 0 failed and 0 ignored, including 5 new tests. New Native comparisons matched saved bytes, cursor, errors, and dot register in 14 cases for 7 categories × insert/r. The first comparison had 14 mismatches because Native silent batch started at the last line while the driver started at the first. Adding the original gg0 to the same Normal command made the start position explicit and preserved all fields, categories, timeouts, and source protections. Retain the original failure as evidence.

Remaining connections are original-byte diagnostics and raw plus execution after load. Keep early rejection for now. Individual success for set/Normal does not justify removing it. This connection also leaves open original-byte diagnostics for unknown commands and search addresses, special-byte replay of copied dot tapes, and all Native ranges in the physical input decoder. Continue verifying types, saves, all states, real PTY, standard gates, and the I/O boundary under the original acceptance criteria.

We captured 3 Native cases for the next diagnostic boundary. With original FF/D800/110000 bytes after `+bogus`, E492 tails in v:errmsg and redir retain those bytes (`native-plus-error/observations.json`). A projected String error is insufficient. Engine already has MessageLine original bytes/display and a path to compose the same lines into an existing file report. Preserve correspondence between existing string errors and line.text. Removing original-byte rejection alone is insufficient.

The design is wrong if set should decode characters the same way as Normal. Actual byte observations for 6 categories × 2 paths currently show different behavior. Search addresses and unknown command diagnostics also require original bytes and remain open after adding the Normal input type.

The work excludes changing the reference or backend, reducing tests, uniformly lossy input conversion, and classifying missing support as a known difference. Unconnected paths, the parent MVP, and latest full CI remain open.

Direct and in-Normal E492 errors were connected to MessageLine in the next fix based on bacf08d. Two new Rust tests for original bytes turning into replacement characters went red to green. All fields matched in Native14 and 3 real PTY cases, and the old 4 groups with 99 comparisons and all 2328 Rust tests/10 standard commands passed. General original-byte diagnostics and raw plus overall remain open.

In 4 Native search-address cases, FF/C3BF moved to line 2, D800 to line 3, and 110000 to line 4, and the search register retained the original input bytes in each case. Next connect the str entry points in search_address and Regex::compile and the char boundary in Expr::Literal/ClassItem. Reading Native character values on the search text side alone does not represent nonscalar patterns or original-byte history.

The 32 Native search pattern conditions and connection plan separating original-byte position, character value, and column width are in [native-pattern-plan.md](native-pattern-plan.md). This supplies the Native golden data and design. The new Rust entry, search address, and raw plus remain unimplemented.
