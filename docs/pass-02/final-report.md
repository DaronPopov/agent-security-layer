# PASS 02 final report

ASL starts with a single zero-dependency Rust library. Its execution request is inert, and its Shirudo surface records the source identity and current qualification status. Actual process outcomes and semantic claims are separate contracts.

## Revisions and preservation

- Starting ASL revision `76a129eb4582508732b2f93e534d116dd19eca64` on clean `main`.
- The final ASL revision is the commit containing this report. Resolve it with `git log -1 --format=%H -- docs/pass-02/final-report.md`.
- Shirudo `main` remained at `3dced1795c8772836f65e3efbcabd1f52f3de022`, with clean porcelain status before and after the pass. PASS 01 reports and upstream source and attribution were preserved.

## Repository composition

```text
.
├── .github/workflows/validation.yml
├── .gitignore
├── AGENTS.md
├── Cargo.lock
├── Cargo.toml
├── README.md
├── rust-toolchain.toml
├── src/
│   ├── lib.rs
│   ├── domain.rs
│   ├── execution.rs
│   └── shirudo.rs
├── tests/
│   ├── contracts.rs
│   └── source_loc.rs
├── docs/
│   ├── pass-01/  (eight existing reports)
│   └── pass-02/
│       ├── architecture.md
│       ├── code-standards.md
│       ├── validation.md
│       └── final-report.md
└── foreign-repos/shirudo/  (independent local checkout)
```

The flat library modules retain separate roles without a second crate. The library root presents the public interface. The domain module owns pure values, the execution module owns input shape and outcome contracts, and the Shirudo module depends on the domain module for capability knowledge. The tests exercise the exported values and repository standards. The workflow delegates to normal Cargo gates. [Responsibility map, graph and API inventory](architecture.md)

## Results

| Item | Result |
|---|---|
| Toolchain | Rust and Cargo 1.100.0, edition 2024, rustfmt 1.11.0-stable, Clippy 0.1.100. Full versions in the validation report. |
| Dependencies | Zero direct, transitive, development or build dependencies. Lockfile lists only ASL. |
| Production source | 172 physical lines across four Rust files. |
| Test source | 207 physical lines across two Rust files. The inline compile-fail doctest counts in production file LOC. |
| Automation source | 41 physical lines in the GitHub workflow. |
| Largest handwritten source | `src/execution.rs`, 120 physical lines. |
| Files above 200 lines | 0 across seven inventoried files. |
| Validation | Exact toolchain, formatting, check, Clippy, tests, release build, LOC, dependency inventory and upstream checks passed locally. |
| Test results | 12 integration tests and one compile-fail doctest passed. |
| Release output | 39,558-byte optimized library archive on Linux x86-64. |

[Validation commands and scope](validation.md)

## Remaining capability qualification

ASL has yet to qualify an executable identity, command mapping, output schema, verification pathway or privilege boundary. A real process supervisor, environment policy and output/deadline enforcement remain unimplemented. The library neither computes an artifact hash nor interprets a security claim. Its capability value records knowledge about the integration.

## Recommended PASS 03

Use a dependency-complete, unprivileged environment to build or obtain Shirudo executables tied to the reference revision. Capture a small real contract matrix starting with version output and read-only artifact inspection. Include malformed input, nonzero exit, missing output and successful structural inspection. Add offline verification only where real fixtures and expected trust inputs establish a defensible oracle. Use that evidence to qualify a narrow command mapping and supervision behavior before widening the public interface.
