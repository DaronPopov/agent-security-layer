# Agent Security Layer

Agent Security Layer (ASL) is a Rust library foundation for a typed interface over Shirudo. ASL defines values for artifact identity, capability knowledge, and native execution outcomes. The Shirudo module records the upstream revision studied in PASS 01 and reports artifact inspection as unqualified.

## Build and validate

Use rustup with Cargo. The repository selects Rust **1.100.0**, edition **2024**, with rustfmt and Clippy. The library has zero third-party Rust dependencies and builds independently of Shirudo.

```sh
cargo test --locked --all-targets
cargo test --locked --doc
cargo build --locked --release
```

The default build exposes data contracts. On Linux x86-64, opt in with `cargo test --locked --features native-shirudo` to build and test the attach-metadata reader. The feature needs a pristine pinned Shirudo checkout, GCC-compatible `cc`, GNU `ar`, Git and the Linux/glibc development headers. The reader reports parsed structure and declared XDP classes. Signature verification and target execution remain separate. [Native architecture](docs/pass-04/architecture.md)

- [Architecture and public contracts](docs/pass-02/architecture.md)
- [Engineering standards](AGENTS.md)
- [Full validation commands](docs/pass-02/validation.md)
- [PASS 01 upstream findings](docs/pass-01/final-recommendation.md)
- [PASS 02 report](docs/pass-02/final-report.md)

Shirudo is an independent project. Its source and license are maintained upstream. A local reference checkout may be kept at `foreign-repos/shirudo`. The studied revision is `3dced1795c8772836f65e3efbcabd1f52f3de022`. [Shirudo source and license](https://github.com/shirudo-dev/shirudo/tree/3dced1795c8772836f65e3efbcabd1f52f3de022)

With `native-shirudo` enabled, pass an owned `ArtifactSnapshot` to
`shirudo::inspect_artifact` for structural upatch observations. BPF load
inspection composes the native container and attachment parsers.
[Artifact API and architecture](docs/pass-05/composition.md)

The same feature exposes `condition::evaluate_kernel_release_prefix` for
offline byte-prefix matching against an explicitly supplied release.
[Predicate API and architecture](docs/pass-06/evaluation-model.md)

For offline deployment reasoning, build a validated `selector::Selector`
from explicit requirements and compare it with another selector. The result
distinguishes proven exclusion from absence of an exclusion. Production CLI
artifact inspection remains unqualified on the current runner, while the
opt-in native artifact API has its own fixture qualification.
[Selector API and architecture](docs/pass-07/architecture.md)

The default build also exposes immutable locked-memory policy and pure resource
evaluation. The native feature adds observation and admission through the
`asl-memlock-exec` helper, which can apply and verify an operator-authorized
soft-limit increase in a child. PASS 08 reproduced Shirudo's startup failure
under the runner's 8 MiB hard limit. Operator configuration supplies the budget.
[Resource admission and qualification](docs/pass-08/final-report.md)

## Qualify a runner's memory-lock allowance

Build the operator driver and helper, then pass trusted absolute paths and
independently verified digests for the pinned production executables. Use the
directory containing their staged runtime libraries as the final argument.

```sh
cargo build --locked --release --features native-shirudo --bin asl-memlock-exec --example qualify_memlock
scripts/qualification/run.sh /absolute/new-results-dir \
  /absolute/shirudo OPERATOR_SHA256 \
  /absolute/shirudo-build BUILDER_SHA256 /absolute/staged-library-dir
```

The inherited backend uses the running account's actual ceiling and runs only
feasible budgets. Exit 26 preserves the partial matrix. An authorized operator
must provision a higher finite ceiling outside ASL. For the default 256 MiB
sweep, an approved one-shot system service can start the runner under a
non-root account with `LimitMEMLOCK=8M:256M`, `NoNewPrivileges=yes`, and empty
capability sets. Verify the resulting limits inside that context before
running the matrix. [Policy and prerequisites](docs/pass-09/runner-design.md)
· [Provisioning authority](docs/pass-09/provisioning-authority.md)
· [PASS 09 results](docs/pass-09/final-report.md)
