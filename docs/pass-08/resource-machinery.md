# Resource machinery

The default Cargo build exposes `resource` for immutable policy and pure evaluation. With `native-shirudo`, `admission::observe` reads the current process's locked-memory limits and `admission::execute` supervises an isolated helper. The helper and the library share the scalar C ABI. The helper applies limits before replacing itself with the target via exec.

Only Linux x86-64 GNU locked memory is in scope. Offline artifact inspection, condition matching and selector comparison keep their existing entry points and resource behavior. An orchestration caller can compose those APIs with resource admission according to its own command policy.

Build the helper with `cargo build --locked --release --features native-shirudo --bin asl-memlock-exec`. Provide the absolute path of the resulting trusted helper to `admission::execute`; provide a separately trusted absolute target path through `ExecutionRequest`. Supply an explicit operator budget and, if allowed, a ceiling for a child soft-limit increase.

[Execution admission](execution-admission.md) · [Domain and defaults](resource-domain.md)
