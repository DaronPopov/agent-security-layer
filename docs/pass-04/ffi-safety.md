# FFI safety decision

PASS 02 forbade unsafe Rust package-wide. PASS 04 permits two item-local overrides of the package-wide deny lint, both in the private `src/native.rs` module. One covers the ABI declaration and one covers its single call. The crate root's other modules, build script, and integration tests retain the compiler's deny lint. A repository test inventories the exact override sites. Any expansion requires a separate architectural decision. Rust consumers receive only safe functions and owned values.

The adapter borrows immutable bytes for the synchronous call and writes to a distinct writable, aligned Rust stack scalar. Rust initializes both pointers and provides the exact slice length. C checks ABI inputs, keeps objects and allocations on its side, and frees any successful parse before returning. The parser itself cleans up partial allocations. No pointers, callbacks, unwinding or native object lifetimes cross into the public API. See the ABI contract for status, bounds and residual assumptions.

C is part of ASL's trusted computing base when the feature is enabled. The boundary depends on the pinned upstream implementation and supported C toolchain. Native diagnostics exercise the selected path. A subprocess remains the boundary for authority-sensitive operations and workloads requiring independent crash or resource isolation.
