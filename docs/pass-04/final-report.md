# PASS 04 final report

A small native Shirudo computation can run inside ASL under the existing 8 MiB memory-lock limits. The qualified slice parses a bounded attachment metadata block, checks its declared counts and summarizes declared XDP device classes.

| Item | Result |
|---|---|
| ASL revisions | Started at `5576327cb8242ec96d3bcb185d06be830d320a84`. Final revision is the commit containing this report, available via `git log -1 --format=%H -- docs/pass-04/final-report.md`. |
| Upstream | `3dced1795c8772836f65e3efbcabd1f52f3de022`. The original checkout remained clean, including the ignored-file check. |
| Upstream archive | 76 ordinary utility/version objects, 6,507,120 bytes. Useful for upstream tests, with broad dependencies and no stable install interface. |
| Candidate inventory | Indirect/adapter candidates include raw attach records, artifact container views and conditions. Independently reusable helpers include digest encoding, number parsing and XDP aggregation on parsed specs. Defer full attestation, crypto, container integration and generic serialization. Retain quote checking as a subprocess. Exclude startup and target mutations from the in-process API. [Primitive qualification](primitive-qualification.md) |
| Selected native closure | One C adapter and four upstream C files. Three upstream objects contribute to the complete archive beyond the selected parser object. Linked native reachability requires only the adapter, parser and allocation sections. [Dependency closure](dependency-closure.md) |
| ABI and public API | One hidden `asl_shirudo_attachment_v1` symbol. Safe `inspect_attachment_metadata`, counts, summary and typed errors. [ABI contract](abi-contract.md) |
| Unsafe policy | One private module, two item-local lint overrides, one extern declaration and one documented unsafe call. Ordinary modules forbid unsafe code. [FFI safety](ffi-safety.md) |
| Validation | 21 upstream tests in normal and instrumented builds. Default 13 integration tests. Opt-in 18 integration tests and one unit test. Both doctest runs passed. All standard Cargo gates passed. |
| Footprint | 43,324-byte C archive, 102,860-byte native-enabled rlib and 4,510,400-byte linked probe. 42–45 ns per call in the small repeated fixture and 2,220 KiB peak process RSS. [Native validation](native-validation.md) |
| Dependencies | Zero third-party Rust dependencies. The native feature requires Git, a GNU-compatible C compiler and archive tool, and Linux/glibc headers. The probe links libc, libgcc support and the ELF loader. |
| LOC | 974 physical lines across 13 files. Largest file is `tests/native_attachment.rs` at 177 lines. Zero files exceed 200 lines. |

Native extraction adds a shared crash and memory-safety domain. The local diagnostics, target ABI and resource bounds apply to the selected computation and fixtures. Security policy, attachment correctness and target authorization still require independent upstream validation. Cross-architecture builds, exhaustive malformed-input coverage, TSan and allocator-failure injection remain unqualified.

## Proposed PASS 05

Qualify consumption of attach metadata from a trusted artifact snapshot, keeping declared counts, snapshot identity and verification results distinct. Run differential fixture testing against a pinned CLI where native startup is supported, and document how untrusted artifacts stay isolated. Add another direct primitive only if its usefulness and ownership/initialization closure are demonstrated. [Hybrid architecture](architecture.md)
