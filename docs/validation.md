# Validation

Run commands from the repository root. Set up the [pinned native checkout](../README.md#install-and-run) before native validation. The [CI workflow](../.github/workflows/validation.yml) is the reference for the default and native checks.

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
cargo test --locked --all-targets --features native-shirudo
cargo test --locked --doc --features native-shirudo
cargo build --locked --release --features native-shirudo
bash tests/shell_tools.sh native-shirudo
bash tests/shell_session.sh native-shirudo
bash tests/shell_control.sh
```

Batch is a separate Cargo package. Run `cargo test --locked --manifest-path container/batch/Cargo.toml --all-targets` for its Rust tests. Run `bash container/test.sh asl:local-production` against a [locally built image](install.md#docker) for shipping regression. The coexistence and operator tests are linked from [qualification](qualification.md).

The historical [native sanitizer recipes](https://github.com/DaronPopov/agent-security-layer/blob/89bdb873a471b8fed2c6728e549dd1b5e74ec544/docs/pass-14/validation.md) and [guard harness](https://github.com/DaronPopov/agent-security-layer/blob/89bdb873a471b8fed2c6728e549dd1b5e74ec544/docs/pass-15/validation.md) include the reduced pinned upstream suites.
