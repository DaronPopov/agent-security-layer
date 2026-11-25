# Agent Security Layer engineering rules

These rules apply to every ASL implementation pass.

- Read the relevant pass evidence before changing contracts. Keep upstream Shirudo independently maintained and preserve its pinned revision, license and attribution.
- Use the exact stable Rust toolchain in `rust-toolchain.toml`, standard Cargo, rustfmt and Clippy. Commit the lockfile. Keep the current Cargo package intact until a demonstrated boundary requires a split.
- Keep every handwritten source file at or below 200 physical lines after formatting. Count blank lines, comments, attributes and tests. Keep the Cargo LOC check current when introducing a new source format. Refactor around responsibility or ownership when a file approaches the limit.
- Use narrow, acyclic modules and the smallest necessary public API. Each production module must own a present responsibility. Avoid placeholder implementations, registry patterns and speculative extensibility.
- Use explicit errors and exhaustive handling of closed domain alternatives. Keep transport errors, process termination, protocol errors and reported verdicts distinct. Handle failures explicitly.
- Use ownership and borrowing for resource lifetimes. Avoid unnecessary allocation, cloning, dynamic dispatch and mutable global application state. Introduce traits for demonstrated substitution or independently testable boundaries.
- Use the standard library by default. Document the concrete need and alternatives before adding a dependency. Keep unsafe Rust denied by Cargo. Only the documented item-local ABI overrides in the private native module are permitted. Document the pointer, length and ownership proof for each call. Changes require a separate architectural decision. [FFI safety and authority](docs/architecture/authority.md)
- Keep invocation policy separate from native process mechanics. Treat arguments, output and external state as separate boundaries. Tie supported commands and security claims to actual upstream contract evidence.
- Run the documented validation gates before completing a pass. State which behavior was exercised and which capabilities remain unqualified. [Validation](docs/pass-02/validation.md)
