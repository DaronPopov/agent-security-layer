# ASL architecture

One Cargo package, with a default suite of pure Rust contracts and an optional Linux x86-64 GNU native boundary. The public API remains at the crate root and at `resource`, `admission`, `shirudo`, `condition` and `selector` under their existing feature gates.

```mermaid
flowchart TD
    Q[Qualification runner] --> E[Qualification example]
    Q --> S[Shell process primitives]
    C[Shell entrypoint] --> Q
    C --> S
    C --> B[Bounded ASL stdio session]
    B --> T
    C --> T[Read-only command adapter]
    T --> A
    T --> P
    E --> A[Resource policy and admission]
    A --> X[Execution and capture]
    A --> R[Private resource ABI]
    X --> H[Disposable memlock helper]
    H --> R
    H --> CLI[Shirudo production executable]
    R --> K[Linux kernel]
    CLI --> K
    P[Shirudo library interfaces] --> D[Immutable domain values]
    P --> N[Private Shirudo ABI]
    N --> U[Pinned upstream routines]
```

Arrows show call or invocation direction. The qualification driver is an operator experiment client. The permanent shell entry point dispatches a fixed read-only adapter and delegates operator qualification explicitly. Library consumers can use the Rust facade directly. Offline parsing and comparison do not enter the subprocess execution path.

| Source owner | Files and consumers |
|---|---|
| Domain | `src/domain/mod.rs`, `artifact.rs`. Immutable artifact identity, snapshots and result/error values shared by the root facade and Shirudo interfaces. |
| Authority | `src/authority/{mod,resource,admission}.rs`. Pure resource policy plus the native admission entry point, used by library callers and the qualification driver. |
| Execution | `src/execution/{mod,capture}.rs`. Execution contracts and bounded subprocess supervision used by admission. |
| Shirudo | `src/shirudo/{mod,condition,selector}.rs`. Structural artifact inspection, offline evaluation and comparison, and interpretation of known startup diagnostics. Root module declarations preserve exact public paths. |
| Private native boundary | `src/native/{mod,resource}.rs`, `native/{shirudo,system}/`. Four Shirudo ABI functions and one Linux memlock function. The disposable helper shares the private scalar resource glue with the library. |
| Package and build | Cargo files, toolchain pin, `build.rs`, `src/lib.rs`, `src/bin/memlock_exec.rs`, `src/bin/{asl-control.rs,control/}`, `examples/qualify_memlock.rs`. Cargo owns package discovery. Build script verifies the independent checkout, compiles C and links the archive. |
| Shell control | `shell/asl.sh`, `shell/core/process.sh`, `shell/control/registry.sh`. Fixed registry, dispatch, diagnostics and absolute executable checks, with a separate bounded stdio session worker and jq envelope normalizer. The legacy runner path only delegates. |
| Qualification | `qualification/{run,policy,resources,experiments,diagnostics,report,test}.sh`. Operator experiment policy, host memory checks, trials, observations, evidence and fixture validation. |
| Regression | `tests/contracts.rs`, `resource_contracts.rs`, `public_imports.rs`, `source_loc.rs`, the five `native_*.rs` suites, the five C ABI harnesses and `{control_adapter.rs,shell_control.sh,shell_tools.sh}`. Cargo and standalone test runners exercise public contracts, boundary behavior and source gates. |
| CI and policy | `.github/workflows/validation.yml`, `AGENTS.md`, `.gitignore`. CI runs default/native Cargo gates, Bash checks and pin verification. Engineering policy constrains the package and unsafe boundary. |
| Historical reports and fixtures | PASS 01–02 contracts and architecture, PASS 03 CLI inventory/build with Java fixture, PASS 04 native closure, PASS 05 artifacts with BPF fixtures, PASS 06 condition, PASS 07 selector, PASS 08 resource admission and PASS 09 runner evidence. PASS 03/05 fixture paths remain consumed by tests and qualification. |
| Generated and external | Cargo `target/` is generated. `foreign-repos/shirudo` is an independent pinned checkout, neither bundled ASL code nor a Git submodule. Historical transcripts and measurement records are authored evidence data. |

[Authority law](authority.md) · [Workload preservation](workload-preservation.md) · [Shell control](shell-control.md) · [Session binding](session.md) · [Path and validation map](migration.md) · [Container deployment](container.md)
