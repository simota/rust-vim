# Parser fuzzing

Use nightly-2026-11-06 and cargo-fuzz 0.13.2 on Linux. The default cargo-fuzz build with ASan, debug assertions, and overflow checks exercises the pure regex AST and Ex parsers. These targets exclude search execution and OS I/O.

```sh
rustup toolchain install nightly-2026-11-06 --profile minimal
cargo +nightly-2026-11-06 install cargo-fuzz --version 0.13.2 --locked
python3 scripts/fuzz.py regex_parser
python3 scripts/fuzz.py ex_parser
```

Run each target for at least 1800 seconds. `RV_FUZZ_SECONDS` can increase the duration and rejects values below 1800 seconds. The maximum input size is 16 KiB, the per-input timeout is 10 seconds, and the RSS limit is 1024 MiB. The API accepts UTF-8 strings, so invalid UTF-8 input is out of scope. Returning a syntax error is normal. Panics, sanitizer errors, and violations of declared invariants count as failures. Each target has a different fixed seed.

`seeds/` contains tracked initial inputs, `corpus/` contains inputs accumulated during runs, and `artifacts/` contains inputs that reproduce failures. The runtime corpus is untracked. The script neither deletes nor minimizes it, and also saves it as a CI artifact. Result JSON and logs go to `target/fuzz-results/<target>/`. The JSON records checks for the exit code, whether libFuzzer itself ran for the required duration, and whether the lockfile stayed unchanged.

Reproduce with `cargo +nightly-2026-11-06 fuzz run <target> <artifact file> --fuzz-dir fuzz -- -runs=1`. This reruns a fixed input and does not replace a 30-minute fuzzing run.
