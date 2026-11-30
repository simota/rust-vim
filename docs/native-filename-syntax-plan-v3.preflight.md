# Filename substitution plan preflight

Covers revision 3 of `native-filename-syntax-plan.md`. Preserve the first edition and revision 2 sheets. T2 / inspected + Native136 executed. Product implementation remains unverified. Follow the user's instruction to decide without asking and use Native as the reference. No external refutation or delegation.

## Dependencies and ownership

```mermaid
flowchart TD
  A[Original Ex command ByteText] --> B[Filename or shell expansion]
  C[Completion pattern ByteText] --> D[Shared modifier parser new connection]
  B --> D
  D --> E[Pattern / replacement ByteText new connection]
  E --> F[New Engine string substitution API]
  F --> G[Existing Regex compile_string_text]
  F --> H[Existing Replacement string_mode]
  F --> I[Existing FilenameSubstitution value and diagnostic]
```

We read the files in the plan's evidence section for the existing boxes. Only the new parser and API connections remain unimplemented. Failure scenario: rebuilding ByteText from a str slice loses the distinction between FF and Unicode. Own a slice of the original suffix and pass ByteText from all 3 entry points. Store no separate raw positions (invariant: original bytes preserved).

## Offsets and allowed ranges

```mermaid
flowchart LR
  A[Original suffix storage offset] --> B[Scan ASCII syntax]
  B --> C[pattern / replacement span]
  C --> D[Extract ByteText from original slice]
  B --> E[Check positions of consumed raw bytes]
  E -->|Outside fields| X[Existing error]
  E -->|Inside fields| F[Run substitution]
  F --> G[Advance command by original used]
```

Failure scenario: permitting raw delimiters would make Native's byte delimiters diverge from current str char scanning. The plan allows raw bytes only in pattern/replacement and rejects raw delimiters before execution. Feeding the output name length into used would omit the following `:t` or bar, so used is only the original storage offset. Both rules are explicit in the plan. Partial UTF8 delimiters remain outside general support.

## I/O continuation

```mermaid
sequenceDiagram
  participant E as Ex parser
  participant P as Existing pending command
  participant R as Root file I/O
  E->>P: Save original ByteText command and resolved
  E->>R: Existing ModifyFilename path and ASCII modifiers
  R->>P: Path with request ID
  alt ID matches
    P->>E: Resume with original command and additional resolved paths
    E->>E: Rerun substitution from original field slice
  else stale
    P->>P: Ignore under existing rules
  end
```

Confirmed original command ownership in `rv-engine/src/ex.rs:598`. Failure scenario: saving state for Io loses raw suffix positions. The plan keeps raw syntax out of Io request modifiers and continues reparsing the original command. Completion keeps the original suffix and resolved path and follows the same rule. Extend existing tests to cover cancellation, stale responses, failure, and ordering of multiple path requests without a new state machine (UNVERIFIED until implementation).

## Value and diagnostic failure paths

```mermaid
flowchart TD
  A[String substitution] --> B{regex compile}
  B -->|Success| C[Substitute value bytes]
  B -->|Recoverable E54 or similar| D[Retain original value and Native diagnostic]
  B -->|Unsupported syntax| E[Existing Err]
  C --> F[Subsequent modifiers]
  D --> F
  F --> G{Result empty?}
  G -->|Empty| E
  G -->|Has value| H[Return value and diagnostic to caller]
```

Failure scenario: Native process exit1 was mistaken for a capture failure across all 136 cases. Measurements confirmed E54 only for cases 130/131, no diagnostics for the other 134, and values for all 136. The oracle pins error positions and full text and checks more than process success. A new driver that drops values on recoverable errors breaks the contract, so typed byte input must return both value and diagnostic. Preserve the old str driver output format.

Reviewed all 4 views and the ownership/offset/continuation/diagnostic boundaries. Persistent schema, network, and new thread views are unnecessary because the plan makes no changes there. There are 0 unresolved rank 1–3 design issues. Implementation, all input combinations, and actual Main acceptance are UNVERIFIED. Preflight success is separate from product success.


## Isolation of comparisons and next implementation

```mermaid
flowchart LR
  A[Final Root text replacement source] -->|copy2 with matching SHA and attributes| B[Independent filename worktree]
  C[Existing followup source and runtimes pinned] --> D[Same Native19 supervisor]
  B --> E[One Rust build in independent target]
  E --> F[Next Engine136 golden]
  D --> G[19 groups complete and audit]
  G --> H[Root text replacement acceptance commit]
  F --> I[Next implementation and separate verification]
  H --> J[Bring only the next changes back to Root]
  I --> J
```

Failure scenario: the next build overwrites executables under comparison, or preliminary fixes get counted in the previous phase's acceptance. Separate target and worktree and bring changes back to Root only after acceptance. `source-before.json` is the baseline for the next change, and the 19 text groups retain a separate source/runtime manifest. The same executables are untouched as long as no build targets Root or existing followup. Before starting the first independent test, we confirmed in the OS that no other Rust build was running. Reviewed all 5 views. Only sequencing and isolation changed, and the prior 4 views' API/value/failure contracts remain the same. The next implementation and overall acceptance are UNVERIFIED.


## Advancement over overlong bytes in pattern and input

```mermaid
flowchart LR
  A[pattern C181] --> B[Existing parser canonical A and continuation 81]
  C[input C181] --> D[Physical group is 2 bytes]
  D --> E[Advance by canonical width 1 to continuation 81 with new fix]
  B --> F[Membership check for base and continuation values]
  E --> F
  F --> G[Original 2-byte span and capture]
  H[raw NUL pattern] --> I[Terminate expression with new fix]
  I --> J[Empty pattern or E54 for unclosed capture]
```

Failure scenario: using physical width on the pattern side breaks Native expectations for overlong star and combining marks. The first width correction was falsified by 6 existing tests and reverted. We aligned input-side advancement with upstream NFA clen/canonical behavior. New 136 and additional 48 cases passed, as did existing Native32, negative lookahead, and all 852 tests. Recompilation of the old matcher control was confirmed and it exited nonzero (counterfactual-matcher.json). Early termination at raw NUL yields Native E54 inside a capture and an empty pattern outside an expression, retaining all Native136 expectations. All 6 views were reviewed. Actual Main/driver/all standard gate acceptance remains UNVERIFIED.
