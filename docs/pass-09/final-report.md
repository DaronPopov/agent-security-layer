# PASS 09 final report

PASS 09 extends commit `1ae13bdaa908ba1cf64c362b4f6d4aa5a342c75c` with an unprivileged inherited-limit qualification runner. It reuses PASS 08 through a purpose-built Rust example and the installed-in-tree helper. The sandbox-independent authority boundary is the external operator's inherited ceiling. Pinned upstream source and existing ASL public contracts were preserved.

The actual runner provided 8 MiB soft and hard. Forty supervised production trials and four separate syscall diagnostic trials reached the same memory-lock failure. Every larger budget was unavailable. The hard-ceiling increase attempt returned EPERM. No successful startup threshold or production recommendation was established. The optional system-service launch is documented as an external prerequisite and was not exercised. No container backend was implemented.

The Bash suite passed 19 checks. All default and native Cargo gates, five ABI sanitizer harnesses and 67 upstream unit/fixture cases passed. There are zero third-party Rust dependencies and zero handwritten sources above 200 lines. [Validation](validation.md)

- [Runner and configuration](runner-design.md)
- [Provisioning authority and prerequisites](provisioning-authority.md)
- [Qualification matrix](qualification-matrix.md)
- [Memory residency](memory-residency.md)
- [Profiles and evidence](resource-profiles.md)
- [Performance](performance.md)
