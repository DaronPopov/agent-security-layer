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
selector operations, OCI SHA-256 digest normalization, BPF guard-name comparison,
and execution admission. It requires Git, a compatible C compiler and `ar`, Linux/glibc headers, and an independent pristine
`foreign-repos/shirudo` checkout at
`3dced1795c8772836f65e3efbcabd1f52f3de022`. Shirudo is independently maintained
and licensed upstream. [Shirudo source and license](https://github.com/shirudo-dev/shirudo/tree/3dced1795c8772836f65e3efbcabd1f52f3de022)

## Shell control

The read-only shell surface uses Bash, GNU timeout and the release adapter
built in this checkout. Build with the native feature for tool availability.
A default-feature build or absent adapter reports the native tools unavailable.

```sh
cargo build --locked --release --features native-shirudo --bin asl-control
shell/asl.sh help
shell/asl.sh capabilities
shell/asl.sh authority observe
shell/asl.sh artifact inspect < docs/pass-03/qualification/structural-java.upatch
shell/asl.sh condition evaluate '6.8' '6.8.12'
shell/asl.sh selector compare --arch x86_64 -- --arch aarch64
shell/asl.sh digest normalize "sha256:$(printf '%064d' 0)"
shell/asl.sh guard compare-name shirudo_bpffs_s shirudo_bpffs_sb
```

Machine-readable commands emit a single schema-1 JSON line on success and
diagnostics on stderr. Supply artifact bytes through stdin. Each invocation
has a five-second deadline. An observation or comparison never authorizes a
native operation. The adapter uses the qualified library routines in a
disposable command process. It does not enter production Shirudo CLI startup.
[Input grammar, statuses and trust assumptions](docs/architecture/shell-control.md)

## Bounded stdio session

Use the same release build and jq 1.7 or later. The session accepts one
schema-1 ASL request per line. It shares the read-only registry and supports
capabilities, invoke, reset and shutdown.

```sh
printf '%s\n' \
  '{"schema":1,"id":"r1","op":"invoke","tool":"authority observe","args":[]}' \
  '{"schema":1,"id":"r2","op":"shutdown"}' |
  shell/asl.sh session
```

A session grants no authority. It processes requests serially, caps frames
at 64 KiB, and applies idle, tool and overall deadlines. Reset preserves
the request count and existing deadline. [Bounds, framing and responses](docs/architecture/session.md)

## Container deployment

The pinned Linux amd64 image exposes the same read-only shell and stdio session.
A separate operator-only image runs the memory-lock sweep. Delegated batch
checks its runtime envelope before dispatch. Stock Docker rejects that mode.
[Build, runtime and authority contract](docs/architecture/container.md)

## Operator qualification

The separate inherited-limit experiment remains available to operators. Build
its driver and helper, then provide trusted absolute paths and independently
verified digests for the pinned production executables.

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
- [PASS 12 session report](docs/pass-12/final-report.md)
