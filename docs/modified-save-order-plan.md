# modified option and save response ordering (accepted)

Design v2 Q1 (explicit changes made after the request) and Q2 (separating recovery data from the modified flag) were resolved by implementation, preliminary regressions, and full verification. The final rules moved to [decisions.md](decisions.md#ordering-of-modified-settings-and-save-responses), and duplicate provisional steps were removed.

All 2489 Rust tests, including 10 new Core, 12 Engine, and 3 Ex tests, passed, as did 10 standard commands and all 15 groups, including 392 new states and 7 real PTY pairs. We verified ownership of actual saved revisions and manual generations, later clear/force, additions to the same undo group, unchanged save counts on recovery completion, the regular save guard, and baseline preservation on all reset. All evidence is indexed at /tmp/rust-vim-modified-032c5eb-audit/final-evidence1.json.

modifiable, the M3 parent, M4–M5, and release criteria remain open.
