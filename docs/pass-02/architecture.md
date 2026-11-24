# Architecture

One Cargo package exports a library. Three flat source modules keep domain values, execution contracts and Shirudo-specific qualification separate. A CLI, additional crate and production executor have no current consumer.

```mermaid
flowchart TD
    Consumer --> Library["lib · public surface"]
    Library --> Domain["domain · pure values"]
    Library --> Execution["execution · inert request and outcome contracts"]
    Library --> Shirudo["shirudo · source pin and qualification"]
    Shirudo --> Domain
    Execution --> Std["Rust standard library"]
```

The diagram shows actual code dependencies. A future command implementation can map Shirudo operations to execution requests after qualification. There is currently no call from the library to an upstream executable.

| Module | Responsibility | Public interface |
|---|---|---|
| `lib` | Public exports and module visibility | Root exports for the domain and execution contracts, plus the `shirudo` namespace. |
| `domain` | Content identity and observed semantics | `ArtifactId::from_sha256` and `as_sha256`, `Capability`, `ReportedVerdict`. A digest is supplied by the caller and carries no verification guarantee. Filesystem locators use standard path types. |
| `execution` | Native request and independent outcomes | `ExecutionLimits::new` and accessors, `ExecutionRequest::new` and accessors, `ExecutionOutcome`, `TransportFailure`, `ProtocolOutcome<T>`, `ProtocolError`. |
| `shirudo` | Upstream source reference and qualification status | `SHIRUDO_REFERENCE_REVISION` and `artifact_inspection()`. The function returns `Unknown`, meaning ASL has yet to qualify the command. |

The request borrows an absolute executable path and OS-native arguments, and owns its limits. Syntax checks reject relative paths and embedded NULs. Limits require a positive duration and a nonzero byte cap per stream. A trusted caller must supply the executable path. Path shape alone provides no executable provenance, existence or authorization evidence. The request contains no launch method and holds no process resources.

`ExecutionOutcome` uses the standard owned process output and native termination status, including distinct stdout and stderr byte buffers. `ProtocolOutcome<T>` records interpretation separately. A reported verdict carries the peer's statement. Neither transport completion nor the verdict establishes verified evidence. Dedicated metadata, verified evidence and authority types await concrete qualified inputs with meaningful construction rules.

Future execution must establish environment control, executable identity, deadline and output enforcement, child reaping and descendant supervision. These are implementation obligations. Authority stays external, with signing and target operations in separate contexts. [PASS 01 semantic contracts](../pass-01/semantic-contracts.md) · [PASS 01 security boundaries](../pass-01/security-boundaries.md)
