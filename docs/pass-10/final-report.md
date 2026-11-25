# PASS 10 consolidation report

Baseline `846b442645c2ad133d43ed36a51978dfb6793e9b` on main matched origin/main before edits. The independent Shirudo checkout was pristine at `3dced1795c8772836f65e3efbcabd1f52f3de022`. All PASS 01–09 reports and evidence were kept at their original paths. [Owner inventory and dependency diagram](../architecture/README.md) · [Path map](../architecture/migration.md)

## Repository shape

| Metric | PASS 09 baseline | PASS 10 |
|---|---:|---:|
| Tracked files, including evidence and documentation | 144 | 155 |
| Tracked authored files, excluding fixture and evidence directories | 123 | 134 |
| Handwritten source files | 45 | 51 |
| Handwritten physical source lines | 4,074 | 4,240 |
| Rust package code under src, including the helper | 1,292 | 1,298 |
| C adapters and headers | 420 | 420 |
| Qualification shell body and test | 486 | 483 |
| Permanent shell plus compatibility delegate | 0 | 44 |
| Standalone qualification Rust driver | 135 | 135 |
| Test source lines, including shell regression | 1,552 | 1,667 |
| Build script and workflow lines | 189 | 195 |
| Tracked root fan-out | 14 | 16 |
| Immediate src fan-out | 13 | 7 |
| Sourced shell modules | 5 | 6 |
| Executable shell entry points, including test scripts | 2 | 5 |
| Largest handwritten file | 188, tests/native_selector.rs | 188, same file |

Authored source counts use the repository physical-line rule and include CI YAML. Generated Cargo files under target and the separate upstream checkout are excluded. Root fan-out grows because shell and qualification now have separate visible owners and the published compatibility path remains. The new source files comprise one Rust ownership module, two permanent shell files, a compatibility delegate, and two focused test files. The remaining additions are this report and four current architecture documents.

## Preserved contracts and validation

Cargo layouts now group domain, policy, capture, Shirudo operations and FFI by owner. Public import spellings, feature gates, binary and example names, all five native ABI signatures and visibility, and seven item-local unsafe overrides are unchanged. Shared Bash code handles explicit diagnostics and absolute executable checks. The qualification runner continues to own subprocesses and disposable directories. The permanent shell implements help and fixed qualification delegation. Initialization, shutdown and reset are lifecycle contracts, with no persistent state or additional commands. [Authority](../architecture/authority.md) · [Shell lifecycle](../architecture/shell-control.md)

Both before and after, the formatting, locked checks/builds, Clippy, source cap, dependency inventory, five sanitizer ABI harnesses, 67 upstream unit/fixture cases and 19 runner checks passed. Cargo moved from 17 to 18 default tests and 49 to 51 native tests because public import coverage adds one default test and a further feature-gated test. Each lane retained one compile-fail doctest. Bash syntax, ShellCheck and the new shell control regression passed. No third-party Rust dependencies were added.

The baseline and final production regression each completed 40 unprivileged trials at the inherited 8 MiB ceiling. The final route went through the new public shell delegation. Child admission and limit verification succeeded in all 40. All exited 1 at upstream memory locking with the same empty stdout and startup diagnostic. The final runner exited 26 for ten unavailable larger budgets, and parent limits remained 8 MiB. No higher ceiling was attempted. Production startup, dispatch, startup threshold and workload memory remain unqualified. The prerequisite is an operator-provisioned runner with a larger finite inherited envelope. [PASS 09 provisioning prerequisite](../pass-09/provisioning-authority.md)

## Footprint and timing

| Optimized artifact | PASS 09 bytes | PASS 10 bytes |
|---|---:|---:|
| Default Rust rlib | 97,754 | 99,410 |
| Native Rust rlib | 332,500 | 335,854 |
| Native C archive | 62,626 | 62,626 |
| Helper ELF | 487,256 | 487,272 |
| Qualification driver ELF | 562,920 | 563,096 |

The rlib grows with module relocation and metadata changes. Small linked size differences were measured with the same pinned toolchain. The native C archive size is unchanged. No runtime optimization is claimed.

| Measurement | Before | After |
|---|---:|---:|
| In-process preflight | 114.83 ns | 115.07 ns |
| Preflight, helper, trivial target and reap | 0.7003 ms | 0.7013 ms |
| Version trial ASL interval to failed startup, median (min–max) | 3.743 (3.442–3.799) ms | 3.747 (3.480–3.800) ms |
| Version trial wrapper wall, median (min–max) | 8.253 (8.127–8.454) ms | 8.213 (7.955–8.460) ms |

Preflight uses the PASS 08 scratch benchmark with seven batches of 200,000 observations and admissions. The trivial execution uses seven batches of 100. The baseline reused the benchmark linked against the unchanged PASS 08 library code and the PASS 09 helper. The final benchmark was relinked against the consolidated crate. Version rows are ten repetitions per lane with the same pinned production binary and inherited allowance. Wrapper timing is per trial and excludes the once-per-run shell delegation. Differences are small compared with measurement spread.
