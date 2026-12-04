# Documentation index

The files in this directory fall into two groups. When they disagree, the
current references win over the working records.

## Current references

These describe the present contract and are updated with the code.

| File | Contents |
| --- | --- |
| [design.md](design.md) | Architecture, data model, compatibility policy, test strategy, roadmap |
| [known-differences.md](known-differences.md) | Intentional differences from Vim |
| [implementation-checklist.md](implementation-checklist.md) | Feature checklist and open items |
| [human-verification.md](human-verification.md) | Items that need a hosted CI run or a manual check |
| [ci.md](ci.md) | What hosted CI checks and how to run the full local verification |
| [recovery.md](recovery.md) | Save safety and crash recovery |
| [performance.md](performance.md) | Performance targets and measurements (raw data in `performance-*.json`) |
| [ex-coverage.md](ex-coverage.md), [regex-coverage.md](regex-coverage.md) | Ex and regex coverage |
| [third-party.md](third-party.md) | Behavior and data derived from Vim and other projects |

## Records

These are append-only logs or documents frozen when their work item closed.
Their status lines, counts and "remaining" notes describe that moment, not
the current code.

- [decisions.md](decisions.md): design decisions and their rationale, in order.
- [progress.md](progress.md): verification log. Only its "Current status"
  section is kept current.
- [bug-ledger.md](bug-ledger.md): bugs found by the 2026-12-01 differential hunt.
- [clarity-ledger.md](clarity-ledger.md): the 2026-12-04 audit for ambiguity and redundancy, with items still on hold.
- Plans, handoffs, audits and observations for single work items:
  `*-plan.md`, `*-diagnosis.md`, `*-audit.md`, `*-observations.md`,
  `native-*.md`. The ones that state an acceptance or completion say so in
  their first lines; for the rest, check the checklist and design for the
  current state.
- Preflight snapshots (`*.preflight.md`, `*.preflight*.html`): review sheets
  kept unchanged as evidence for the revision named in their first line. The
  plan file of the same name is the later text.

Evidence paths under `/tmp/` and links into `../target/verification/` point to
local, untracked artifacts of the machine that produced the record. They are
not part of the repository and are absent from a fresh clone.
