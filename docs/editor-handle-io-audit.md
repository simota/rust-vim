# Editor::handle I/O boundary audit

This audit covers the Editor assembled by the executable at 2e26196, its built-in ExHandler, and normal dependencies. It records both static boundaries and runtime observations for acceptance of the cross-cutting check.

## Boundaries and data

The handle at `rv-engine/src/lib.rs:833` is synchronous. It takes an Event and returns a Vec of Effects. Undo time synchronization in `rv-engine/src/undo.rs:11` copies the injected clock into Buffer and performs no time query.

Editor's save callback is an `Rc<dyn ExHandler>` (`rv-engine/src/lib.rs:454`). The product injects `rv_ex::Executor` at `rust-vim/src/app.rs:522`. Event/Effect paths, Snapshot, FileMeta, strings, identifiers, and ExitStatus are data types that carry no open files, sockets, or I/O callbacks. Snapshot/Buffer hold Core's in-memory Rope, Arc, history, and related data.

The built-in Executor trait implementation starts at `rv-ex/src/executor.rs:52` and translates parsing, completion, and resumption into Editor values and owned requests. For filename completion, `expression` returns a descriptor. The separate `expand_completion_filename_pattern` takes a resolve callback, and its caller is Root's `rust-vim/src/fileio/completion.rs`. Termcode lookup and reset callbacks consult Editor's maps of current and default values.

Root's Effect handling performs actual I/O. The submit function in `rust-vim/src/app.rs` handles RunShell, SearchHighlights, Clipboard, SaveFile, CompleteFilename, LoadFile, and SetTimer. Root also obtains and injects the initial environment, terminal profile, and configuration.

The ability to pass any external ExHandler to the synchronous trait does not itself guarantee purity. External implementations must honor the contract. Reaudit after changing a callback implementation or injection site.

## Classification of normal dependency candidates

Offline, locked, all-features metadata shows **19 packages** normally reachable, including Engine/Core/Ex/Regex. The earlier count of 20 was a typo. The set of names matches the old metadata. Dev dependencies are excluded. We searched for host APIs, aliased imports, unsafe/FFI, path checks, clocks, process/thread operations, output, and similar candidates, then classified them below. This is static evidence. Counts of string matches do not measure reachable I/O.

| Component | Assessment |
| --- | --- |
| rv-core / rv-engine / rv-ex / rv-regex | No direct host endpoints. Engine's ExitStatus and ReadonlyWrite are a data type and an identifier |
| fancy-regex 0.20.0 | The delegate in use passes from options_to_rabuilder through options_to_raconfig. Vendored explicit pool_capacity(1) avoids CPU queries. VM trace output is disabled by the 0 normally passed by captures_input. The guarantee does not extend to unused RegexSet or arbitrary Write expanders |
| regex-automata 0.4.18 | The explicit value above bypasses the CPU query for Config's default pool capacity. No normal callers of with_available_parallelism_capacity |
| regex-cursor 0.1.5 | Uses an in-memory SnapshotCursor. The cache's thread_local does not create a thread. The default pool capacity is fixed at 8, and host input candidates are in tests |
| regex-syntax 0.8.11 | Thread Builder is cfg(test). canonicalize normalizes Unicode/intervals and does no Path operations |
| aho-corasick 1.1.5 | Stream APIs need caller-supplied Read/Write. The current path uses in-memory Input and supplies no I/O object |
| ropey 1.6.1 | from_reader/write_to need caller-supplied Read/Write. Core uses in-memory Rope operations |
| log 0.4.35 | No features, default NopLogger and max level 0. The product sets no logger or level. Reaudit if a logger is introduced |
| memchr 2.8.3 | libc candidates are in docs and output is in tests. SIMD/CPUID checks CPU features for memory searches and reads no files |
| smallvec 1.16.4 | io Write feature disabled. The Write implementation itself extends in memory and flush returns Ok |
| bit-set 0.8.0 / bit-vec 0.8.0 / slotmap 1.1.1 | Output candidates are in rustdoc. In-memory set and arena operations |
| str_indices 0.4.4 / unicode-segmentation 1.13.3 / unicode-width 0.2.3 | Indexing, segmentation, and width of in-memory strings. Output candidates are in rustdoc |

Metadata, search candidates, and raw results before classification are in `/tmp/rust-vim-handle-io-audit-db6b860`.

## Runtime boundary observations

With GDB on Linux/x86_64, we paired handle entries with actual returns and observed syscall entries and returns in between. Heap, anonymous memory, and private synchronization are candidates to allow, but the 7 cases below made 0 syscalls inside handle. Syscall stops count both entry and return and are not a count of unique syscalls.

| Path | handle entry/return | Verified result |
| --- | --- | --- |
| Save after Insert | 10/10 | Text after inserting X and actual saved bytes |
| Independent save after read | 30/30 | alpha/gamma/beta and saved bytes, original file and other unchanged |
| Independent save after edit | 30/30 | gamma and saved bytes, original file and other unchanged |
| Independent save after filter | 33/33 | Uppercase text and saved bytes, original file unchanged |
| Filename Tab completion | 14/14 | Switch to other and gamma text, original file and other unchanged |
| Shell | 21/21 | Actual process launch, text and original file unchanged |
| Search miss | 4/4 | Search failure diagnostic, text and original file unchanged |

All 7 cases had 0 violations/errors and exit 0. Outside handle, we observed open/read/fsync/rename, directory traversal, process creation, and other calls. Applying the same v3 monitor to the pre-fix cold regexp case detected 42 violations, including cgroup reads, across 13/13 entries and returns. This confirmed the monitor catches the known violation. Product and monitor script SHAs matched before and after.

Separately, the Linux regression at commit 444d24c ran 6 unguarded and 6 guarded cases in independent processes and verified 2 controls for forbidden open/write. All original 24 Native comparison groups passed. This accepts the cold compile fix and does not enumerate every input sequence for handle dynamically.

With glibc 2.43, freeing a substitution's temporary allocations can trigger an allocator read of `/proc/sys/vm/overcommit_memory`. The regression disables heap trimming in its child processes to isolate editor and regex I/O. The seccomp filter still traps the same descriptor calls, and both deliberate open/write controls run with the same allocator configuration. Removing the explicit regex pool capacity in an isolated build still triggered the filter in five guarded cases.

## Failed runs and limitations

The first supplemental audit specified a TMPDIR that did not exist, so file operations failed even during regular execution. We kept the original results, created the directory, and reran the audit. GDB output also interleaved with inferior stdout, so v3 saved fd1 write entry buffers separately and verified the full state JSON.

strace unwinding failed to reach the handle frame even for a known violation. Absence of handle on the stack is not evidence of purity. GDB results likewise provide runtime evidence for the selected 7 paths and do not generalize to arbitrary callbacks or unused public APIs.

Raw results, the negative control, 7 paths, source searches, and metadata are also in `target/verification/named-input-and-io-audit-96b1584.tar.gz` (SHA in the adjacent sidecar). We cross-checked the static inventory against current source and normal dependencies, the save callback contract, and the conditions for reaudit.

## Standard HashMap seed retrieval and acceptance check

We also audited indirect I/O from the standard library. In the local rustdoc source for the rustc 1.92.0/ded5c06cf in use, RandomState at std/hash/random.rs:68 obtains its first seed into thread-local storage, then increments k0 in memory. On Linux, std/sys/random/linux.rs:164 obtains the initial seed from getrandom.

Editor::default calls Options::default at rv-engine/src/lib.rs:587, initializing the same thread's seed via HashMap collect at options.rs:354. Editor contains Rc<dyn ExHandler> and is not Send, so safe APIs cannot move it to another thread. New std HashMap/HashSet instances inside subsequent handle calls use the same thread-local seed without fetching OS randomness again.

The GDB stack at getrandom entry confirmed RandomState::new → Options::default → Editor::default → ex_driver::main. Randomness retrieval occurred entirely outside handle, followed by 10 entries/10 returns, 0 internal syscalls, 0 errors, exit 0, and the expected X insertion and saved bytes. This relies on the current standard library implementation. Reaudit when updating the toolchain.

The final check saved SHA/mode for 397 source files across the 19 normal packages. The 111 source files in the 4 lower-level crates and 6 actual Root runtimes match acceptance of the original 24 Native groups for the cold compile fix. The preceding 8 standard gates on the same product source all passed with 2292 Rust tests, 0 failed, and 0 ignored. This change only updates the acceptance documents and checkmarks. Full CI is running separately on a pinned 2e26196 checkout. Acceptance of this cross-cutting item is distinct from success for M3-M5 or full CI.

The case name invalid-regex is retained in the original runtime evidence, but the observed diagnostic was a search miss. It does not count as verification of a syntax compile error. The final acceptance JSON is handle-final-acceptance.json. Standard library evidence and the additional trace are in std-source/ and host-boundary-v3/write/random-v4-result.json.


## Reaudit after adding terminal code name completion (base 55776d2)

We reaudited Ex's completion.rs/terminal_codes.rs and new completion_names.rs. The new path constructs candidates from 84 fixed termcap names, 144 key names, and effective input names owned by Editor. Name sorting, empty value exclusion, and case comparisons are in memory. Types, the save callback, Root dispatcher, and dependency direction are unchanged. include_str reads at compile time. The 19 normal packages now have 398 source files. Of the 397 files in the previous acceptance, only 2 Ex files changed, and the other 395 retained their SHA/mode, alongside 1 new file.

We froze the 6 rebuilt actual runtimes, 1123 non-doc source files, and 2 pinned Native executables, then reran the original 7 paths plus terminal name completion, totaling 8 paths with 167 entries/167 returns. We confirmed 0 internal syscalls, 0 violations, 0 errors, expected text and saved bytes, and exit 0 throughout. All observed fields, independent saves, and TTY state matched in 19 real PTY cases for terminal names and the original 36 real PTY cases for terminal values. The same source passed the 8 standard gates with 2296 Rust tests, 0 failed, and 0 ignored. The old 24 Native groups remain acceptance evidence for the 2e26196 configuration.

New records are in /tmp/rust-vim-dynamic-termcode-55776d2/acceptance.json and handle-final. The final source/runtime/Native audit found 0 differences. Full CI on a separate 2e26196 checkout failed the readonly PTY observation. This reaudit and the new feature's passing checks do not count as full CI success.
