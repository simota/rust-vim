# Pinned configuration for rust-vim

We keep a local copy of the published fancy-regex 0.20.0 crate. The original archive's SHA-256 is `20ed7f62ce0ae0da1a8b93c3c7104ab7e0760a74491e097c701fff966e945390`. We retain the original LICENSE and source with a 1-line runtime change in `src/compile.rs`, adding `RaConfig::new().pool_capacity(1)` in `options_to_raconfig`. We require at least `regex-automata` 0.4.18, which provides this API, and pin the vendored unit-test lockfile to the same version. The main project already resolved 0.4.18.

The default pool capacity queries the CPU count, reading Linux cgroup files inside Editor, which runs synchronously without I/O. An explicit capacity allows the pool to be built without the query. A capacity of 1 is the number of cache lines in the pool and can affect contention across threads. Matching rules and backtracking limit settings are unchanged.

`crates/rust-vim/tests/editor_handle_io.rs` checks cold search and substitution with fd I/O forbidden. When updating dependencies, compare this patch again with the original distribution.
