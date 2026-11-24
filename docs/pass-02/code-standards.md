# Code standards

The permanent engineering rules are in [AGENTS.md](../../AGENTS.md). Cargo applies `unsafe_code = "forbid"` to package targets. The toolchain pin selects the compiler, Cargo, rustfmt and Clippy as a single stable release.

The Cargo integration test in `tests/source_loc.rs` enforces 200 physical lines after formatting. It walks the repository, including untracked files, and discovers Rust, common script/source extensions, extensionless shebang scripts, Makefiles and GitHub automation YAML. It skips top-level VCS metadata, Cargo output, the independent upstream checkout, vendor source and symlinks. Documentation and fixture formats outside the source classification are ignored. If a new source format is introduced, add its classification in the same change.

A line-feed terminates a physical line, including CRLF line endings. A final nonempty line without a terminator counts too. The same counting and limit logic is used for the 199, 200 and 201 line tests and the repository scan. The job checks formatting before scanning. Use module boundaries to reduce file length while keeping related behavior together.

Use borrowed OS-native paths and arguments where a caller already owns the data. Use standard library resource types where their contracts match. Add a domain representation when it prevents a concrete ambiguity. An artifact identifier, subprocess transcript and protocol verdict are examples of separate values with different evidence.
