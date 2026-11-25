# Agent Security Layer

ASL provides typed offline operations over pinned Shirudo routines and an
operator-controlled resource admission path for native execution. Keep authority
separate from requirements, observations, and native results. [Architecture and authority](docs/architecture/README.md)

## Build and test

Use Cargo with the repository's pinned Rust **1.100.0**, edition **2024**. ASL
has zero third-party Rust dependencies.

```sh
cargo test --locked --all-targets
cargo test --locked --all-targets --features native-shirudo
```

The default build exposes immutable contracts and pure memlock policy.
On Linux x86-64 GNU, `native-shirudo` adds artifact inspection, condition and
selector operations, and execution admission. It requires Git, a compatible
C compiler and `ar`, Linux/glibc headers, and an independent pristine
`foreign-repos/shirudo` checkout at
`3dced1795c8772836f65e3efbcabd1f52f3de022`. Shirudo is independently maintained
and licensed upstream. [Shirudo source and license](https://github.com/shirudo-dev/shirudo/tree/3dced1795c8772836f65e3efbcabd1f52f3de022)

## Shell control and qualification

`shell/asl.sh help` lists the shell surface. The only delegated operation is
the inherited-limit qualification runner. Production callers use the Rust
library APIs. Build the qualification driver and helper, then provide trusted
absolute paths and independently verified digests for the pinned production
executables.

```sh
cargo build --locked --release --features native-shirudo --bin asl-memlock-exec --example qualify_memlock
shell/asl.sh qualify-memlock /absolute/new-results-dir \
  /absolute/shirudo OPERATOR_SHA256 \
  /absolute/shirudo-build BUILDER_SHA256 /absolute/staged-library-dir
```

The existing `scripts/qualification/run.sh` command accepts the same six
arguments. Exit 26 retains feasible results and records budgets blocked by the
inherited ceiling. An authorized operator provisions any larger ceiling outside
ASL. On the current 8 MiB runner, resource admission passes and production
startup fails at memory locking. Startup, dispatch and workload budgets remain
unqualified. [Operator prerequisites](docs/pass-09/provisioning-authority.md)
· [Shell contract](docs/architecture/shell-control.md)

- [Engineering rules](AGENTS.md)
- [Validation and path map](docs/architecture/migration.md)
- [PASS 10 consolidation report](docs/pass-10/final-report.md)
