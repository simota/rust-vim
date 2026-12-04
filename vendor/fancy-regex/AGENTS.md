## Contributing

See the @CONTRIBUTING.md guide for details.

## Code Standards

### Required Before Each Commit
- Run `cargo fmt` before committing any changes to ensure proper code formatting

### Development Flow
- Test: `cargo test`
- Full CI check:
  - `cargo check --no-default-features`
  - `cargo check --no-default-features --features "unicode,perf,variable-lookbehinds"`
  - `cargo check --no-default-features --features "unicode,perf,variable-lookbehinds,leftmost_longest"`
  - `cargo test --examples`
  - `cargo test --features leftmost_longest`
  - `cargo check --benches`

## Key Guidelines
1. Follow Rust best practices and idiomatic patterns - avoid writing unsafe code
2. Maintain existing code structure and organization unless asked to reorganize
3. Write unit tests for new functionality
4. Document public APIs and complex logic. Suggest changes to the Markdown documents when appropriate
5. If you can avoid unnecessary cloning by doing a mem swap, please do. Performance is a feature.
6. When adding strategies to the optimizer, remember that it runs before analysis, so avoid rewriting the expression tree in such a way that a (possibly) easy node could become a hard node, unless you can prove (with benchmarks) that it will improve performance in all situations. i.e. don't add possessiveness/atomic grouping to nodes which regex-automata can handle natively, because it would force use of the VM/backtracking-engine when it may have been able to go through a more efficient DFA previously.

## Tests

Tests are considered to be unit tests if they are inside `mod test` of a Rust source code file which is in the `src` folder and not in the `tests` folder. One exception could be `lib.rs` because it ties everything together, so here could be integration or unit tests. Prefer writing unit tests where possible, unless it makes sense to have an integration test. Documentation tests can be written for integration testing, the bonus being that it also improves documentation at the same time. But this should only be done when it will really bring benefit. There is no need to have many similar but mainly duplicate doc/integration tests, which just check that a different error is raised etc.

When adding unit tests, try to follow the conventions used in the file, like calling private methods from the `mod test` section instead of more integration style testing building new Regex instances.

If some Oniguruma tests fail (or no longer fail), update the ignore file (`tests/oniguruma/test_utf8_ignore.c`) accordingly.

### Unit Tests
Unit tests are also useful for checking private methods behave as expected which could be hard or time consuming to test end to end via an integration test.
For tests that need to check compilation errors, unit tests in `analyze.rs` or `compile.rs` (depending which file emits the error) should suffice.
