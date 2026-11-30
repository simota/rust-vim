# Native pattern plan preflight

Covers `native-pattern-plan.md`. The rules are to distinguish original bytes, character values, and widths, verify exact Native value matching, and preserve existing search history and asynchronous ownership. Implementation is unverified. This reviews the design connections.

## Dependency and data diagram

```text
Ex source ─slice→ Engine ByteText history ─compile→ Regex
                   ↑ Original bytes on reuse          ↓
Core::ByteText/NativeCodepoint ←─ Lexer/AST ─→ Atom predicate
Core::Snapshot ────────────────────────────────→ WordNfa
```

Fits the existing Ex→Engine→Regex→Core direction without bringing higher-layer types or callbacks into Core. WordNfa Context.alias holds original u32 values, but the 2 bits in Atom.non_scalar cannot distinguish exact/range. The plan adds a value predicate to retain that information.

## Lexer state and width diagram

```text
Original byte position p → character value c and sequence length plen
    ├─ Canonical width == plen and starts with a non-combining character → regular atom → next original position
    └─ Different width or combining character → composing sequence → original position p+plen
With quoting, p is the backslash position → some original bytes may be parsed again
```

Preliminary observations for 12 Native cases and 32 fixtures confirmed these branches are required. Merely converting FF to ÿ breaks 2 combining-character controls. Merely converting C0 AA to `*` breaks the distinction between no match and a one-character match. The plan maintains original position and sequence length separately to avoid both simplifications. Verify the concrete AST and lexer implementation with the next red/green checks.

## Matching and failure diagram

```text
Internal scalar program ─candidate→ Native character value predicate ─accept→ Correct original range
                               └ No match → Next candidate
compile error ─original-byte diagnostic→ Stop with history update rules preserved
```

The fancy path currently enters the coordinator for raw Snapshot. A Native pattern against regular Unicode text also needs the coordinator to prevent false acceptance by internal constructs such as `.`. Item 4 of the plan specifies this combination. Runtime limits and predicate propagation into captures and lookaround require implementation verification. Keep the 10 positive/negative set and in/out-of-range cases to catch false acceptance with a 2-bit mask or any-character match.

## Continuation diagram

```text
Ex +word → Wait for Load → Success → Owned inner input → Outer bar
                        └ Failure/interrupt → Cancel (do not advance to outer command)
```

Reuse existing Load/Normal/ExContinuation without an independent queue. Parser success alone does not remove the raw plus guard. Straight-line sequencing needs no new concurrent state machine, but verify integration with existing stale response, confirm, interrupt, and cancellation behavior using the original tests.

Diagrams cover dependencies, original byte flow, lexer states, candidate/match/failure, and Load continuation. No new UI screens or I/O require diagrams. Static preflight is complete, while implementation, performance, all tests, and latest fuzz acceptance remain unverified.


## Search ownership boundary found at a6cfde2

After this preflight, the 32 library conditions were accepted in 639787e. Additional Engine observations found different original-byte rules for the search register, Normal input, and addresses, and 9 differences remain in Root's 12 Normal/address comparisons. We also read and confirmed the String highlight request/previous_pattern and saved search.

```text
Input ByteText → Search ByteText ─→ Synchronous search
      │             └ Request ByteText → worker → Cancellation/revision/ID checks → Render
      └ Saved input ByteText → Native keys → Dot edit
Ex source → Address slice ByteText → Synchronous search → Original-byte diagnostic/existing ACK
```

Keeping a String cache key can reuse requests for patterns with identical proxy displays but different provenance. Fixing only input would lose original bytes again at the worker's previous_pattern or dot. The follow-up plan uses ByteText at all ownership boundaries and projects only diagnostics to display String. Keep I/O and mutable Editor references out of the worker.

Runtime correctness remains unverified. Acceptance covers cancellation and stale arrival of new requests, different text at the same revision, failed and empty searches, offsets/chaining, and operator dot. Preserve the original str wrapper, regular Unicode comparisons, and the order of removing the raw plus guard. This follow-up adds no completion marks or known differences.
