# PASS 03 final report

Build and runtime qualification diverged. The pinned operator CLI and builder linked successfully, but their hardening failed at the runner's 8 MiB hard memory-lock limit. The static quote checker ran successfully and is the only operation family empirically qualified in this pass.

## Revisions and results

| Item | Result |
|---|---|
| Starting ASL revision | `66b7e831ad8154734d7519de40f371a1aceef5df`, clean `main`. |
| Final ASL revision | Commit containing this report. Resolve with `git log -1 --format=%H -- docs/pass-03/final-report.md`. |
| Upstream preservation | Original local Shirudo `main` at `3dced1795c8772836f65e3efbcabd1f52f3de022` was clean before and after. Two disposable clones used that revision without tracked changes. |
| Native executables | Dynamic PIE `shirudo` and `shirudo-build`, and static PIE `shirudo-quote-check`. Static target profile remained unstaged. Sizes, dependency closure, hashes and commands are in [native build](native-build.md). |
| Capability inventory | 23 families. One empirical, 16 source-only in this pass, six blocked for their intended contracts. Startup failures count as observations, with no command qualification. |
| Utility classes | A 8, B 3, C 5, D 5, E 2. Class records utility or dedicated unavailable scope. Qualification is tracked separately. |
| Empirical evidence | 20 invocations including five quote cases. All four available upstream quote-fixture test cases passed. [Commands and transcripts](native-contracts.md) |
| Rust changes | None. Rust 1.100.0, edition 2024, single package, unsafe compiler prohibition and zero direct or transitive dependencies. |
| LOC | 172 production, 207 tests and 41 automation. Largest file `src/execution.rs` at 120 lines. Zero above 200 lines. |
| Validation | Exact toolchain, fmt, check, Clippy, all-target tests, doctests, release build, LOC scan, dependency inventory and upstream preservation passed locally. Twelve integration tests and one doctest passed. |

## Boundary and API decisions

- **Expose as a candidate** a bounded offline quote/body binding check that reports row acceptance or reason. Keep AK identity and freshness requirements external to a row. Consider structural artifact inspection the next candidate once a real CLI run can validate the contract.
- **Compose internally** immutable input identity with native observations and pinned executable/version context. Retain row order, byte identity and diagnostics. Use peer verdicts as observations. [Composition analysis](composition-analysis.md)
- **Restrict or defer** signing, publication, target mutation, dynamic decoder execution and full attestation. Keep allocator, private parser, logging, kernel hooks and test drivers inside their existing domains. [Capability matrix](capability-matrix.md)
- **Retain subprocess integration.** Startup failures are environmental and depend on native hardening. Provenance and runtime limits need qualification. No observed performance or semantic gap justified a direct ABI.
- **Keep the PASS 02 contracts.** Native `Output` correctly represents empty streams and nonzero process exits, including 127 after a loader failure. Process exit 0 can coexist with a rejected JSON row. Per-row outcome is data, distinct from transcript/protocol validity. A future quote adapter will need explicit stdin and batch correspondence, and a raw-output limit. Those are concrete adapter needs when implementation begins. Neither a distinguishing startup stage nor a synthetic verification guarantee is required in current Rust types.

## PASS 04

Start with an unprivileged runner whose existing hard memory-lock limit supports native startup. Exercise pinned version identification and inspect known BPF and Java fixtures, missing files, malformed bytes, and unsupported arguments. Capture exact outputs under planned bounds. The smallest independently usable implementation candidate is the static quote checker with explicit input length, row/output limits and scoped verdicts. Select one narrow adapter after comparing that utility with the inspection results. This evidence supports continued investigation of a constrained observation and validation language. It does not qualify general security program authoring, trusted deployment or enforcement.
