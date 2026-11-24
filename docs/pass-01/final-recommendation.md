# PASS 01 recommendation

Choose **Rust** and **Model A, a subprocess wrapper**, as the basis for PASS 02. The evidence supports the architectural choice. Production CLI contract qualification is still needed before defining a supported command surface.

| Decision item | Finding |
|---|---|
| Revision | Shirudo `main`, `3dced1795c8772836f65e3efbcabd1f52f3de022`. Clean at entry and exit. [Qualification evidence](qualification-evidence.md) |
| Execution architecture | One main C CLI with subcommand dispatch and a separate operator helper reached via exec. The quote checker and support tools have their own entry points. Target enforcement lives across BPF LSM programs, kernel state and measured userspace operations. [Upstream architecture](upstream-architecture.md) |
| Native feasibility | A narrow helper or parser can be source-linked, and an internal test archive exists. Production install targets expose no stable userspace library ABI. Startup hardening, image state, persistent resources and internal ownership rules make full embedding a poor fit. [Native ABI analysis](native-abi-analysis.md) |
| Weighted results | Rust **9.50**, Zig **8.25**, C++23 **8.05**, Go **7.75**, all out of 10. [Language qualification](language-qualification.md) |
| Competing designs | Zig leads on C translation and footprint but needs manual resource-lifetime discipline. C++23 offers strong value modeling and RAII with broader memory-safety and process-integration review. Go leads on standard subprocess supervision while its runtime and less explicit lifecycle typing score lower for this use. [Language qualification](language-qualification.md) |
| Integration model | Preserve the native safety and authorization paths in the official child processes. Use their structured contracts where available. A direct or adapter ABI would add release coupling without a measured benefit. Reconsider a limited hybrid only for a demonstrated gap or bottleneck. [Integration models](integration-models.md) |
| Semantic boundary | Separate artifact identity from path, structure from verification, verification from approval, and observed runtime state from persisted/measured state. Preserve capability scope, backend and evidence expectations. [Semantic contracts](semantic-contracts.md) |
| Risks | CLI schema drift, helper/environment resolution, bounded output, child supervision, ambient credentials and partial commits. Treat operator and target effects as distinct authority domains. [Security boundaries](security-boundaries.md) |
| Empirical result | 43 existing test cases passed in two reduced builds. Four simple language-to-C calls passed. FD rejection preserved caller ownership. Production builds and real CLI JSON capture were blocked by missing dependencies. [Qualification evidence](qualification-evidence.md) |

Rust's standard library supports direct executable invocation, explicit environment and independent stream handling. A synchronous design keeps orchestration small. Native programs already perform compilation, signing, loading and verification. Rust supplies ownership of orchestration resources and checked domain modeling without requiring a scheduler, a native binding layer or a second implementation of those operations. [Rust process command](https://doc.rust-lang.org/std/process/struct.Command.html) · [Rust ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)

## Proposed PASS 02 scope

1. Use a pinned, dependency-complete unprivileged environment. Confirm binary identity and linkage and capture real outcomes for version, read-only artifact inspection and offline verification using fixtures. Include compatible JSON, malformed inputs, usage, absent JSON, failures and unsupported revisions.
2. Qualify a minimal synchronous subprocess boundary. Verify exact argv, controlled executable/helper and environment, bounded output, independent stdout/stderr, timeout and child reaping. Confirm the intended supervisor handles startup hardening and descendants.
3. Model the read-only distinctions demonstrated by the fixtures, particularly parsed metadata versus verified evidence and semantic verdict versus transport outcome. Select stable typed fields and make unknown schemas explicit.
4. Use those contract tests as the exit condition. Signing, publication, privileged target operations and DSL design remain later scope.

The smallest experiment that could materially change the integration choice is a pinned real CLI contract run on a representative read-only operation. Reconsider the boundary if necessary semantics are inaccessible through structured output, or if measured startup dominates a representative workload. No comparative wrapper performance or production release compatibility is inferred from the leaf probes.
