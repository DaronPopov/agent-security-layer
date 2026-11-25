# PASS 08 final report

PASS 08 started at PASS 07 commit `9a4be36410f65cfa7fee12b9664544a49a034b79`. It adds locked-memory policy, deterministic admission and verified child-local configuration. The pinned upstream revision remains `3dced1795c8772836f65e3efbcabd1f52f3de022`. Existing offline native operations retain their public contracts.

The runner reproduced the Linux memory-lock failure with the original 8 MiB soft/hard pair and after a real 4-to-8 MiB child soft-limit increase. Observed mappings at the lock call were 28,960 KiB for the operator and 25,380 KiB for the builder. Linux denied an increase to the runner's hard ceiling, including unlimited. Production startup, dispatch for version and artifact inspection, and a workload-qualified budget remain open. The default policy therefore requires the operator to specify a budget and leaves automatic adjustment disabled.

All Cargo validation passed with 17 default tests, 49 native tests and one doctest in each lane. Five standalone ASL ABI harnesses and five pinned upstream unit suites passed. Zero third-party Rust dependencies were introduced. The handwritten source limit gate passed. Complete in-process preflight measured about 115 ns. Full helper, exec and reap of a trivial command measured about 0.708 ms. [Validation](native-validation.md) · [Performance](performance.md)

- [Resource machinery](resource-machinery.md)
- [Domain](resource-domain.md) and [evaluation](resource-semantics.md)
- [Execution admission](execution-admission.md) and [process isolation](process-isolation.md)
- [Memory-lock analysis](memory-lock-analysis.md) and [CLI qualification](cli-qualification.md)
- [Native ABI decision](native-resource-abi.md) and [dependency closure](dependency-closure.md)
