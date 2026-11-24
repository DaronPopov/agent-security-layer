# Validation

Local results were obtained on Linux x86-64 using the repository's exact toolchain pin. Rust 1.100.0 is a verified stable release. [Rust 1.100.0 release announcement](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/)

| Tool | Observed version |
|---|---|
| rustc | `1.100.0 (0ef1bc386 2026-11-09)` |
| Cargo | `1.100.0 (3acc79c0c 2026-11-05)` |
| rustfmt | `1.11.0-stable (0ef1bc3860 2026-11-09)` |
| Clippy | `0.1.100 (0ef1bc3860 2026-11-09)` |

Run from the repository root.

```sh
rustup show active-toolchain
rustc --version
cargo --version
cargo fmt --version
cargo clippy --version
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
cargo test --locked --doc
cargo build --locked --release
cargo test --locked --test source_loc repository_source_files_within_limit -- --nocapture
cargo tree --locked --target all
```

All gates passed locally. All-target tests passed 8 contract tests and 4 LOC tests, with no ignored tests. One compile-fail doctest passed. A temporary nested untracked Rust file triggered a validation failure at 201 lines and was removed before re-running the gate. The dependency tree contains only ASL. Cargo built a 39,558-byte optimized `target/release/libagent_security_layer.rlib` locally.

Check upstream in a separate checkout. Its expected HEAD is `3dced1795c8772836f65e3efbcabd1f52f3de022` and porcelain status with ignored files included should print nothing. PASS 01 documents are tracked independently in ASL.

```sh
git -C foreign-repos/shirudo rev-parse HEAD
git -C foreign-repos/shirudo status --porcelain=v1 --ignored
```

The GitHub Actions workflow runs the same Cargo gates and verifies the pinned upstream checkout. The workflow has been added for pushes and pull requests. Results in this report are from local runs.
