# Performance measurement

`sh scripts/bench.sh` is the official measurement entry point. It builds in release mode with all features and records both gates based on at least 100 individual real PTY timings and trends from Criterion. It exits nonzero if either check fails. JSON and Criterion output go to `target/performance/observations.json` and `target/criterion/`, respectively. Collect final release evidence again in a fresh clone of the latest commit.

`sh scripts/bench.sh --diagnostic` checks the wiring with 2 samples per condition and Criterion `--test`. Statistical measurement and performance gates require the official run, which passes only with every condition and at least 100 samples for each.

## Measurement scope

- Use an 80-column × 24-row terminal. Launch the executable in a real PTY. Set `HOME` and `XDG_CONFIG_HOME` to empty measurement directories so normal startup has no configuration or history.
- Measure startup from immediately before child process creation until the PTY receives the first screen's synchronized rendering end sequence.
- Measure file open time from process creation through worker I/O, decoding, Rope construction, and completion of output for the frame that first displays the content. Exclude the initial blank loading screen as an endpoint.
- After loading and positioning, measure Insert mode input latency from immediately before writing 1 key to the PTY until its rendering output is complete. Alternate X insertion and Backspace and also verify that the inserted X appears in screen output.
- Prepare multiline ASCII, multiline Unicode, and single-line files of 100,000,000 bytes each (decimal 100 MB). Unicode includes Japanese, combining characters, emoji, and Tab. Finish generating and syncing files before measurement. Keep UTF-8 sequences intact. The page cache is warm, so the results provide warm-cache evidence only.
- Measure input at the start and end of each file. Move to the end of a single line with `$`. Positioning is outside input latency but still fails if it takes over 30 seconds.
- Measurements end when the PTY receives terminal output and exclude host display and GPU time. Verify Escape acceptance, `:q!`, and termios restoration outside measurement.

Pin all 10 conditions in METRICS in `scripts/performance.py`. Save raw individual nanosecond timings and nearest-rank median, p99, and maximum in JSON. Input p99 must be under 16 ms, and every startup and open sample must be under 30 ms and 1 second, respectively. The gate uses these limits independently of means.

M4 enabled synchronized rendering, so the harness waits for a frame bounded by DEC mode 2026 start and end. Earlier measurements below used the cursor-show sequence as the end marker.

Criterion calls the same Python harness from `iter_custom` and returns the sum of measured key or startup times only. Keep file generation, positioning, and exit costs out of Criterion timings. Use Criterion's estimated mean to track trends, separate from the p99 gate.

## Initial diagnosis

The [raw data](performance-baseline.json) comes from the 2026-11-06 diagnostic with 2 samples each. The formal gate was unmet. The host used AMD Ryzen 9 8945HS, Linux x86_64, and rustc 1.92.0. Native code matched 6f0f610. The measured binary's SHA-256 was also recorded.

| Condition | Maximum (2 samples each) |
| --- | ---: |
| Startup | 2.364 ms |
| Open multiline ASCII | 156.769 ms |
| Open multiline Unicode | 200.702 ms |
| Open single line | 284.654 ms |
| Input at ASCII start/end | 0.244 / 0.214 ms |
| Input at Unicode start/end | 0.197 / 0.269 ms |
| Input at single-line start/end | 333.976 / 11,052.218 ms |

Single-line input latency exceeded the target. Retain the condition, improve whole-line String conversion and width/grapheme scanning to the end, then run formal measurements with at least 100 samples and Criterion statistical measurements. M1 performance checks remained open at this point.

The manually dispatched `Performance measurement` workflow (`.github/workflows/performance.yml`) runs the same official command in Docker and preserves raw data on failure. Substitute verification for a hosted run requires passing formal measurements locally.

## Isolating single-line costs

A temporary measurement program passed a single line of 100,000,000 characters to the same release library to isolate operations (1 diagnostic measurement, separate from official PTY samples).

| Operation | Elapsed time |
| --- | ---: |
| Convert entire line to String | 51.472 ms |
| Enter Insert / insert 1 character at start | 144.430 / 101.065 ms |
| Calculate display position / render at start | 51.793 / 49.647 ms |
| Move to end with `$` | 2,824.569 ms |
| Enter Insert / insert 1 character at end | 1,353.767 / 1,311.578 ms |
| Calculate display position / render at end | 3,517.807 / 3,419.055 ms |

Copying the full line alone exceeds 16 ms, and at the end there is additional grapheme and display width scanning from the start. Buffer position conversion, engine cursor correction, and view positioning and wrapping need access without whole-text String conversion and reusable in-line position data.

The in-line display position index and formal measurements left open here were completed in “Formal measurements after indexing” below.

## After switching to borrowed Line

In the [diagnostic data with 2 samples each](performance-borrowed-lines.json), maximum input time at the start of a single line fell from 333.976 ms to 0.551 ms. The end still took 8,671.064 ms and missed the 16 ms target. All 10 conditions were retained. Formal gates with at least 100 samples each and Criterion statistical measurements were pending.

In 1 diagnostic isolating operations, borrowing the line took 0.003 ms, entering Insert and inserting at the start took 0.015 ms and 0.021 ms, and moving to the end, entering Insert, and inserting there took 0.002 ms, 0.001 ms, and 0.005 ms. Position calculation and rendering at the start took 0.003 ms and 0.157 ms. At the end, position calculation took 4,397.898 ms and rendering took 4,165.223 ms because both still scanned from the start. Next use an in-line display position index for those operations. Per-character rendering scan costs increased, so the overall optimization remains open despite the improvement at the start.

## Formal measurements after indexing

On 2026-11-06, `sh scripts/bench.sh` exited 0. The real PTY gate ran 100 samples for each of all 10 conditions, and Criterion ran statistical measurements for all 10. [All samples and Criterion means and confidence intervals](performance-indexed.json) were saved, including executable SHA-256, base build commit, and whether there were uncommitted changes.

| Condition | p99 (ms) | Maximum (ms) |
| --- | ---: | ---: |
| Startup | 2.201445 | 2.993410 |
| Open multiline ASCII | 163.919174 | 166.304728 |
| Open multiline Unicode | 217.072218 | 219.109637 |
| Open single line | 193.703730 | 196.085116 |
| Input at ASCII start | 0.248198 | 0.267495 |
| Input at ASCII end | 0.186502 | 0.195570 |
| Input at Unicode start | 0.229704 | 0.241316 |
| Input at Unicode end | 0.190138 | 0.193926 |
| Input at single-line start | 0.714499 | 0.944603 |
| Input at single-line end | 0.354609 | 0.358687 |

Criterion estimated means were 1.726897 ms for startup and 167.979076 ms for ASCII, 209.725449 ms for Unicode, and 192.268515 ms for single-line opens. Input ranged from 0.171744 to 0.556164 ms, with 0.318450 ms at the end of a single line. These statistics track trends separately from the p99 gate above.

Renderer resumes from in-line checkpoints and, for a known immediately preceding edit, reuses the prefix before the pre-edit grapheme. Short lines are uncached. Rebuild for stale documents, widths, or untracked revisions. Tests matched screens and viewport with the existing scanning version for Unicode, Tab, control characters, edits, line insertion, resizing including width 1, document switches, and bulk edits.

The first query at a distant unindexed position, or invalidation after a width change or untracked edit, requires an index-building scan. The input gate still measures input after positioning as defined previously, with unchanged definitions and conditions. It provides evidence only for measured operations after setup, without establishing first-response latency for all operations. For the final release, rerun the same gate with M2–M5 implemented in the latest clone.

M1 performance and 100 MB load exit criteria are verified. Nightly execution itself is recorded in human-verification, and save fault injection/recovery and implementation from M2 onward remain separate open items.

## After adding save backup detection

The 2026-11-06 `sh scripts/bench.sh` run after adding backup discovery to startup loads also exited 0. [Remeasurement of all 10 conditions × 100 samples and Criterion](performance-recovery.json) showed startup max 2.744832 ms, 100 MB load max 218.678406 ms, maximum input p99 0.564538 ms, and single-line end p99 0.314800 ms. The M1 performance gate passed again with original conditions and thresholds. This is M1 evidence. Verification in a fresh clone after final M5 remains pending.

## Load and redraw efficiency pass

Measured on 2026-11-30 on a shared 4-vCPU Linux VM with rustc 1.97.0. This host is roughly 3× slower than the earlier one, so compare only within this section. The base binary and the optimized binary ran alternately in each round of `scripts/performance.py` (same fixtures, same conditions) so that host drift affects both equally. Per-key instruction counts come from callgrind (`(Ir after 300 keys − Ir after 100 keys) / 200`, 2 MB fixtures), which is deterministic and unaffected by PTY noise.

Changes:

- `ByteText::split_count` / `split_ranges`: loading counted lines with `split('\n').count()`, copying every line into a new `ByteText`. Counting and slicing now borrow ranges; `split` itself is unchanged.
- `ByteText::c1_controls`: byte scan for the `C2 80..=C2 9F` lead pair instead of decoding every character.
- `arabic_display`: rejects lead bytes that cannot decode to U+0600..=U+06FF (including the overlong forms Native accepts) before decoding the character.
- `Line::raw_byte_at` / `raw_utf8_at` / `decoded_grapheme`: return immediately when the buffer has no raw bytes.
- `Frame` / `Cell`: `clone_from` reuses cell allocations, and the two per-redraw "remember previous frame" sites use `Frame::store_in`.

| Condition (100 MB, PTY) | Base mean / p50 / p95 (ms) | Optimized mean / p50 / p95 (ms) |
| --- | ---: | ---: |
| Open ASCII lines (n=20) | 468.1 / 460.1 / 510.9 | 298.8 / 295.2 / 326.5 |
| Open Unicode lines (n=20) | 636.3 / 624.0 / 668.0 | 394.5 / 394.9 / 420.1 |
| Open single line (n=20) | 575.7 / 563.4 / 660.9 | 350.5 / 342.3 / 387.9 |
| Input ASCII start (n=360) | 0.864 / 0.776 / 1.413 | 0.693 / 0.617 / 1.012 |
| Input ASCII end (n=360) | 2.400 / 2.073 / 3.827 | 1.777 / 1.690 / 2.253 |
| Input Unicode start (n=1100) | 0.718 / 0.638 / 1.081 | 0.645 / 0.568 / 1.062 |
| Input Unicode end (n=1100) | 1.588 / 1.366 / 2.388 | 1.422 / 1.185 / 2.226 |
| Input single-line start (n=360) | 1.380 / 1.277 / 1.876 | 1.317 / 1.181 / 1.809 |
| Input single-line end (n=1100) | 1.582 / 1.405 / 3.057 | 1.532 / 1.318 / 2.942 |
| Startup (n=100) | 3.809 / 3.452 / 5.765 | 3.671 / 3.438 / 4.921 |

| Per-key instructions (callgrind) | Base | Optimized | Change |
| --- | ---: | ---: | ---: |
| ASCII lines | 22,633,312 | 17,781,545 | −21.4% |
| Unicode lines | 11,958,560 | 9,118,317 | −23.8% |
| Single line | 12,857,846 | 10,089,235 | −21.5% |

Peak RSS when opening each 100 MB file and typing 200 keys stayed at 213–214 MB. User CPU time fell from 0.798 s to 0.607 s (ASCII) and from 0.785 s to 0.648 s (Unicode). Minor faults on the single-line file fell from 127,487 to 78,716.

PTY p99 and maximum input latencies are not statistically distinguishable between the two binaries on this host. Across repeated runs the base binary's own p99 moved by about 1 ms, and single outliers above 8 ms appeared for both binaries. The deterministic instruction counts above are the evidence for the input improvement.

Remaining known costs: the first `$` on the 100 MB single line still takes about 17 s here, because each grapheme goes through several random-access rope lookups (`RopeSlice::byte`) during the first index build. Opening a file still copies the decoded text once (`&str` to `String`) before building the rope.

## Rendering, measuring and editing efficiency pass

Measured on 2026-12-01 on the same kind of shared 4-vCPU Linux VM (rustc 1.97.0; the code also builds with the CI toolchain 1.92.0). Compare only within this section. The base is 8164013. As in the previous pass, the base and optimized binaries ran alternately in each round of `scripts/performance.py`, and per-key instruction counts come from callgrind (`(Ir after 300 keys − Ir after 100 keys) / 200`, 2 MB fixtures, X/Backspace alternating).

Changes:

- Line index and line drawing: a lone printable ASCII byte in a buffer without raw bytes always takes one cell with no head padding, expansion or shaping, so the per-grapheme width/display/expansion/shaping lookups are skipped for it. A test renders the same text with and without a raw byte elsewhere in the buffer (which forces the general path) and compares cells, styles and cursor.
- Frames: the persistent frame is reset in place instead of being rebuilt with `Frame::new` (1,920 `String` allocations per render on 80×24), and the painter writes text into existing cells instead of allocating a `Cell` per glyph.
- Short lines (below the index stride) are measured with the index walk instead of the painter, mirroring the painter's cursor column including its zero-width rule; one viewport preparation reuses the measurement of a line it has already measured.
- `Buffer::line_content` locates a line with one chunk lookup and slices once; `Line::is_char_boundary` checks the chunk holding the byte instead of building an empty slice.
- UTF-8 files are validated with encoding_rs's SIMD check (same validity rules as `str::from_utf8`).
- Backspace returns before copying the cursor line when neither 'softtabstop' nor 'smarttab' is set (it copied the whole line on every Backspace).
- Word motions keep the current `Line` instead of re-slicing the rope for every character.

| Condition (100 MB, PTY) | Base mean / p50 / p99 (ms) | Optimized mean / p50 / p99 (ms) |
| --- | ---: | ---: |
| Open ASCII lines (n=20) | 255.4 / 250.5 / 315.8 | 258.2 / 253.1 / 312.9 |
| Open Unicode lines (n=20) | 339.1 / 342.7 / 376.0 | 265.0 / 264.3 / 295.7 |
| Open single line (n=20) | 296.2 / 291.1 / 341.0 | 289.4 / 286.5 / 334.8 |
| Input ASCII start (n=400) | 0.430 / 0.369 / 0.872 | 0.252 / 0.245 / 0.567 |
| Input ASCII end (n=400) | 0.721 / 0.692 / 1.218 | 0.293 / 0.258 / 0.566 |
| Input Unicode start (n=400) | 0.361 / 0.345 / 0.558 | 0.213 / 0.185 / 0.370 |
| Input Unicode end (n=400) | 0.777 / 0.613 / 2.398 | 0.471 / 0.455 / 1.306 |
| Input single-line start (n=400) | 31.569 / 2.377 / 77.087 | 0.595 / 0.529 / 1.221 |
| Input single-line end (n=400) | 32.832 / 2.371 / 90.348 | 0.201 / 0.189 / 0.401 |
| Startup (n=100) | 3.418 / 3.279 / 5.490 | 3.441 / 3.327 / 4.517 |

A separate 500-sample startup comparison (base 3.410 ms, optimized 3.368 ms mean; Mann–Whitney p = 0.79) and a 60-sample ASCII open comparison (253.8 vs 249.4 ms; p = 0.15) found no significant difference. The single-line input rows were bimodal in the base because every Backspace copied the 100 MB line (about 50 ms); their base p50 falls on the boundary between the two modes.

| Per-key instructions (callgrind) | Base | Optimized | Change |
| --- | ---: | ---: | ---: |
| ASCII lines, start | 3,673,630 | 1,818,274 | −50.5% |
| ASCII lines, end | 9,492,407 | 2,802,376 | −70.5% |
| Unicode lines, start | 2,854,302 | 1,706,774 | −40.2% |
| Unicode lines, end | 6,641,772 | 3,046,617 | −54.1% |
| Single line, start | 5,390,232 | 3,003,030 | −44.3% |
| Single line, end (after `$`) | 4,804,704 | 1,980,825 | −58.8% |

Other operations on the single-line fixture: the first `$` on the 100 MB line fell from 3.7–4.0 s to 0.78–0.91 s; `e`, `b`, `W` and `B` across a 10 MB word fell from 5.5–7.1 s to 1.2–2.0 s. Opening each 100 MB file and typing 200 keys used 0.308 → 0.260 s user CPU (ASCII), 0.388 → 0.272 s (Unicode) and 5.755 → 1.195 s user plus 3.901 → 0.188 s system (single line).

Peak RSS (`ru_maxrss`) for opening the 100 MB ASCII file and typing 200 keys rose from 213.87 to 214.28 MB (+0.19%, 12 runs each). Valgrind massif shows the same peak heap (42,759,603 bytes on a 20 MB file) and 33 kB less allocator overhead. After typing, anonymous memory was 145 kB lower, while file-backed resident pages of the executable were 159 kB higher, consistent with the added fast-path code.

Not changed: undo and `~` on the 100 MB single line still take about 1.5 s, because the edit invalidates the long-line index and the next frame rebuilds it. With 'softtabstop' or 'smarttab' set, Backspace still copies the cursor line, as do Enter with 'autoindent' and Tab with 'expandtab', 'softtabstop' or 'smarttab'. On lines of at least 1,024 bytes the indexed measure puts the cursor one row lower than the scanning painter when it sits on a zero-width shaped character (an alef after lam) at a wrap boundary; short lines follow the painter.
