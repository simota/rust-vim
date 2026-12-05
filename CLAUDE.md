# rust-vim

- Behaviour reference: Vim 8.2.3995, the version pinned in `Dockerfile`. For editing (Normal, Visual and Insert mode, registers, macros, undo, marks) aim for the same buffer text, cursor, registers and marks as that Vim for the same starting buffer and keys. For Ex commands, Vim regular expressions and mappings, match Vim's primary behaviour, including its `E`-numbered errors. Screen layout and message wording beyond the error number may differ.
- A deliberate difference from that Vim is acceptable only when it is listed with its reason in `docs/known-differences.md`.
- Pin behaviour with tests that drive `rv_engine::Editor` directly (integration tests under `crates/*/tests`) whenever the editor can observe it. Use a terminal-level test only for what the editor cannot observe, such as screen cells, bytes written to files or the process exit status.
