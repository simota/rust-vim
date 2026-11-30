# Original-byte replacement string plan preflight (revision 2 snapshot)

Covers native-replacement-plan.md. Product implementation has not started. Rules are R1 “Separate original bytes, character values, and rendering”, R2 “Retain original source through slots, tilde expansion, and asynchronous work”, R3 “Distinguish literal and capture rules”, R4 “Keep guards on unverified paths”, and R5 “Preserve the old public str API and I/O dependency direction”. The plan's ①–⑥ have the same order in every diagram.

## Usage, dependencies, and data

```text
Usage: str callers ──existing wrapper──▶ ① typed Engine [new]
      Original Ex source ──③ slice───▶ ① pattern/replacement bytes
      filename string mode ────▶ ① UTF8 wrapper (rejects raw bytes)

Dependencies: ③ rv-ex ───▶ ①② rv-engine ───▶ rv-core ByteText
                       │    │
                       │    └──▶ ② Pure NativeScreen
                       └───────▶ rv-regex (existing captures)
      ② rv-view / startup_terminal ──▶ Engine prompt
      filesystem I/O ──▶ Root (no additional Engine dependency)

Data: Original source bytes
          ↓ ③ Slice parsed range
        ① PreviousSubstitute ──▶ Tilde expansion/previous_replacement
          ↓ Leading byte and full width of original unit
        ① Literal ByteText ──▶ Reencode only base and append following slice
        ① Quoted ByteText [new] ──▶ Group by original base → leading byte and original following slice
          ↓                        ↓
        Existing capture path           finish quoting/line splitting
          └─────────▶ Edited text/actual saved bytes
        Original source ──② formatter──▶ Logical bytes
                         └───────▶ Physical cells and cursor
```

Existing locations are substitute.rs:22,32,195,451, case.rs:75, lib.rs:555, confirm.rs:79,723, and ex/substitute.rs:61,141. The additions are the typed replacement entry and literal-only path. Reviewed R1/R2/R3/R5. Failure probes use raw FF/UTF8ÿ, overlong 0, and A plus overlong U+0345. Native252 already supplies counterexamples to wholesale canonicalization and capture reuse, so the plan rejects both.

## Execution order, state, and failure

```text
Order: ③ Ex parse → ① prepare → compile → Existing candidate enumeration
                                      ├─Synchronous edit→Existing undo
                                      ├─② Prompt→Typed answer→Existing continuation
                                      └─readonly/Load→Existing request ID→Resume

State: Idle → Compiled
                   ├─No match→Existing E486→Stop following bar
                   ├─Prompt active→y/n/a/q/l→Edit/next candidate/exit
                   ├─Waiting for readonly→Response/interrupt→Existing resume/cancel
                   └─Compile failure→Typed report→Stop following bar
      Prompt active/waiting ──Actual Ctrl-C──▶ Cancel existing queue and retain committed edits

Failure: ① compile ──Error──▶ Retain slots/reports saved in existing order
      ① Expansion ──Zero value──▶ End replacement output (retain outer text tail)
      ② Rendering ──legacy───▶ Compare physical cells and cursor separately
      ③ parse ──Unconnected raw input▶ Reject at guard (leave text intact)
      ④⑤ gate ──Mismatch──▶ Preserve source/executables/failures and defer guard removal
```

Challenged R2/R4 at the prompt → interrupt → continuation and raw replacement → flags boundaries. Preliminary query/error composition reuses MessageLine from the pattern phase and does not reconstruct ByteText from String. Add no new owner for state or request IDs. Preserve the original readonly/Load response order, candidate enumeration quantum, and Ctrl-C behavior.

## Input boundaries, load, build, and proof

```text
Input: External bytes → Existing parse → ③ Pattern/replacement ranges
                           └→ Reject other raw bytes
      Numeric quoting/register input → Existing input conversion → Original Engine source
      Programmatic input → Original source (may have different values)

Load: ① Expanded string → One ByteText scan → Original unit/combining slice
      Preserve existing regex candidate count, input quantum, and execution limit
      ② Terminal width → Existing middle truncation → Width-dependent cells/positions

Build: ① Typed ownership/expansion/golden
        ↓
      ② Prompt/capture/string-mode/readonly regressions
        ↓
      ③ Ex slice/guard/Native252/physical input
        ↓
      ④ Standard gates → ⑤ Pinned comparisons → ⑥ Evidence/commit

Proof: R1 → ① Native252 + ② Prompt/physical cursor
      R2 → ① History + ③ Reuse/undo/continuation/interrupt
      R3 → ① Control/composing + Existing 2890/capture/string mode
      R4 → ③ Negative flags + Keep guard until ④⑤ are complete
      R5 → ④ Old str callers/builds with and without extensions + dependency graph
```

Challenged the boundary between input conversion and the replacement renderer. Observations show that register/numeric FF yields a Unicode ÿ prompt and programmatic FF yields `<ff>`, ruling out an assumption of identical input bytes. The O(n) scan in the load diagram is a design property. Performance remains to be demonstrated, with the final 100 MB/p99/startup targets tracked as separate unmet criteria.

## Screens, operations, and transitions

```text
Screen: [1 Text preview/candidate highlighting]
      [2 replace with <display of original source> (y/n/a/q/l/^E/^Y)?]
      [3 Physical cursor (compare independently of display String length)]

Operations: 1 ← Existing snapshot/candidates/committed prefix
      2 ← ② Original bytes of full caption/Native formatter/background
      3 ← ② NativeScreen + Existing regular/startup positioning rules
      y/n/a/q/l/^E/^Y ← Existing Typed responses/request IDs, no separate reader

Transition: Regular text → Prompt → Accept/reject → Next prompt/text
                     ├─Ctrl-E/Y→Existing scroll request→Same prompt
                     ├─Actual Ctrl-C→Return to text and retain committed edits
                     └─Startup canonical→Newline/VEOF→Existing ACK→Text

Operation: ④⑤ fail → Preserve original source/runtime/input/output
               → Diagnose with the same input → Return to ①–③
      ⑥ Local commit → Full CI in next pinned clone (final completion judged separately)
```

Challenged R1/R4 during prompts, after answers, at ACK, and during follow-up edits. Programmatic 5/6-byte prompts retain the prior command's `u` at the end, while numeric/register prompts leave a space. The plan requires comparing physical cells and the cursor. Preserve all existing regressions for middle truncation, readonly, and canonical.

## Review results

The diagrams cover 14 perspectives: dependencies, usage, data flow, sequence, states, failure, trust, load, build, proof, screen design/spec/flow, and operations. Persistent data lifetime, DB tables/ER, and networking are outside scope because storage format, DB, and communication are unchanged. The data diagram covers in-memory lifetime and ownership.

The largest unproven points are literal grouping and physical prompt projection. Literal grouping has a concrete proposal using existing native_string_step and Native252 counterexamples. Reading existing NativeScreen confirmed ownership of cells/cursor, but applying it to raw captions remains untested. Measure both in ①–② and resolve before guard removal in ③. Preflight is separate from implementation success.

#TODO(agent): UNVERIFIED — Legacy prompt rendering in ②, including long/readonly/canonical, is unverified. Compare with Native cells/cursor before removing the guard. Planning and review were local only, with no external transmission or delegated agent checks.

## Design defects resolved in revision 2

```text
F1/R1: Original FF (invalid) + raw combining character
        ↓ Convert quoted byte to Unicode ÿ and mix into Literal [rejected]
       Save following bytes with the new ÿ as base → Native mismatch
       Keep original FF in Quoted → Split at original boundary → Process following bytes separately [revision 2]

F1/R3: Original lam + raw alef
        ↓ Convert quoted byte to Latin character and mix into Literal [rejected]
       Lose original Arabic joining → Incorrectly reencode alef
       Keep original group in Quoted → Copy original following slice after byte conversion [revision 2]

F2/R4: 252-line JSON still generating → Probe too early [invalid observation]
       Partial success on 100 lines/failure on separate read → Preserve original results
       Same generator actually exits → Pin all 252 lines/hash → Compare 180 targets [revision 2]
```

The 4 mismatches among 150 initial conditions demonstrated F1. Revision 2 retains Quoted and matched output bytes in all 180 cases, the original 150 plus 30 escape/combining cases. F2 was a fixture read ordering issue. Confirm the same generator exits and the input hash matches first, with all conditions/assertions intact. Keep the original independent Rust probe and all failures in /tmp/rust-vim-native-replacements-8fdf8f0. The first plan snapshot is also in that directory's plan-v1.

Revision 2 retains all 14 diagram perspectives and adds Quoted to the data diagram and Native252/independent literal180 to the proof diagram. Only literal output is executed. Actual Engine slots/history/cursor and ② physical projection/long/readonly/canonical are unverified. Resolve them before removing the guard in revision 2 item ③.
