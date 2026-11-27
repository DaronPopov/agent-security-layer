# Agent Security Layer

ASL provides read-only tools for inspecting Shirudo artifacts, comparing selectors and checking inherited execution limits. Use the shell commands directly or send JSON requests over a bounded stdio session. The Rust core has no third-party crate dependencies.

## Install and run

For **Linux amd64 with Docker**, use the [Docker build guide](docs/install.md#docker). It covers building the image from a fresh clone, replacing a local image and checking a clean build.

For **Linux x86-64 GNU with Rust**, install Rust through rustup and have Git, Bash, GNU coreutils, a C compiler, `ar` and glibc development headers available. Install jq 1.7 or later for sessions.

```bash
git clone https://github.com/DaronPopov/agent-security-layer.git
cd agent-security-layer
git clone --no-checkout https://github.com/shirudo-dev/shirudo.git foreign-repos/shirudo
git -C foreign-repos/shirudo checkout --detach 3dced1795c8772836f65e3efbcabd1f52f3de022
cargo build --locked --release --features native-shirudo --bin asl-control
shell/asl.sh capabilities
```

The repository selects Rust 1.100.0 through `rust-toolchain.toml`. Shirudo is independently maintained and licensed upstream. [Pinned Shirudo source and license](https://github.com/shirudo-dev/shirudo/tree/3dced1795c8772836f65e3efbcabd1f52f3de022)

## Use ASL

```bash
shell/asl.sh authority observe
shell/asl.sh condition evaluate 6.8 6.8.12
shell/asl.sh artifact inspect < docs/pass-03/qualification/structural-java.upatch
```

Commands return one schema-1 JSON record on success. Diagnostics go to stderr. Run `shell/asl.sh help` for the command list. [Shell commands and exit codes](docs/architecture/shell-control.md)

Use `session` for multiple requests on one connection.

```bash
printf '%s\n' \
  '{"schema":1,"id":"r1","op":"invoke","tool":"authority observe","args":[]}' \
  '{"schema":1,"id":"r2","op":"shutdown"}' |
  shell/asl.sh session
```

The Docker image also supports concurrent read-only jobs. [Batch usage and resource limits](docs/architecture/container.md) · [Session protocol](docs/architecture/session.md)

## Scope and development

ASL observations grant no execution or mutation authority. Delegated cgroup execution requires an operator-provisioned runtime and remains unqualified in the shipping OCI environment. [Qualification and limits](docs/qualification.md) · [Architecture](docs/architecture/README.md) · [Validation](docs/validation.md) · [Engineering rules](AGENTS.md)
