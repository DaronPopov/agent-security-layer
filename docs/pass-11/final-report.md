# PASS 11 control surface

Started from main and origin/main at `90640bc4eacd04c94582645f37cb5712afafb797`. The independently pinned Shirudo checkout remained pristine at `3dced1795c8772836f65e3efbcabd1f52f3de022`. Public library imports, feature gates, existing executable names, all five hidden ABI symbols and the legacy qualification route remain intact.

The permanent Bash registry exposes help and capabilities, plus four read-only tools: authority observe, artifact inspect, condition evaluate, and selector compare. Operator qualification has an explicit dispatch entry excluded from agent discovery. The default-feature adapter reports the native tools unavailable. The native adapter invoked the existing library APIs for all four operations. Actual outputs included inherited 8 MiB soft and hard limits, a Java load structure, a matched release prefix, and a proven-disjoint selector pair. Nested Bash returned the same observations and left parent limits unchanged. [Grammar, result schemas and lifecycle](../architecture/shell-control.md)

Bash owns fixed dispatch and hands process ownership to GNU timeout. Rust owns argv validation, the bounded stdin snapshot, structural interpretation and result encoding. C bridges to the same native routines. Operator and OS authority remain external. Startup or import creates no session, and no reset, shutdown or shared accounting command exists. The qualification route retains its own workspace and cleanup. No production Shirudo CLI is entered by the read-only adapter. An isolated 8 MiB legacy regression ran four trials. All passed resource admission and failed memory locking before dispatch. No larger budget was attempted. Production startup, dispatch and workload memory remain unqualified. [Authority law](../architecture/authority.md)

## Validation

| Gate | Result |
|---|---|
| Default and native Cargo tests | 20 default, 55 native. Added two default and four native adapter tests with no removals. |
| Doctests, rustfmt, Clippy, locked build/check, source and dependency gates | Passed, including one compile-fail doctest per lane. |
| Native ABI sanitizer harnesses and pinned upstream tests | Five ASan/UBSan/leak harnesses and 67 upstream cases passed. |
| Permanent Bash | Syntax, ShellCheck, sourced-module regression, real default/native discovery and dispatch, nested invocation, timeout on stalled artifact input, I/O failure and interruption with a synthetic backend passed. |
| Qualification | 19 runner checks passed. Four production startup attempts within the inherited 8 MiB allowance reproduced the known blocker. |

The control adapter accepts only the documented argv forms and caller-supplied artifact stdin. Tests cover status and output separation, version probe failure, unavailability, missing and empty fields, malformed and oversized artifacts, 255/256-byte boundaries, argv bounds, NUL handling, metacharacters, unrelated cwd, and process termination. A controlled sleep backend verified no live child remained after deadline or TERM. GNU timeout returned 124 in both cases on this host, so the status cannot identify the cause. The adapter checks its actual output limit and emits a single record; Bash does not capture or trust arbitrary executable output.

## Scope and sizes

| Metric | PASS 10 | PASS 11 |
|---|---:|---:|
| Tracked files, including preserved historical data | 155 | 162 |
| Tracked authored files, excluding fixture/evidence directories | 134 | 141 |
| Handwritten files / physical lines | 51 / 4,240 | 57 / 4,964 |
| Rust lines | 2,766 | 3,306 |
| Bash lines | 596 | 778 |
| C and header lines | 825 | 825 |
| CI YAML lines | 53 | 55 |
| Root / immediate src entries | 16 / 7 | 16 / 7 |
| Immediate src/bin entries | 1 | 3 |
| Largest handwritten file | 188 | 188 |
| Third-party Rust dependencies | 0 | 0 |

The new registry is one sourced module covering discovery, help and dispatch. The adapter separates transport and statuses, native operation translation, and selector argv framing. This keeps each file within the cap and avoids a new parser or general execution framework. Two new tracked tests cover the command binary and real-shell integration. Existing Bash regression and CI were extended. The only other added file is this report. No library or C implementation changed.

The optimized adapter is 446,208 bytes with default features and 496,208 bytes with native support. Existing optimized sizes were unchanged: default rlib 99,410 bytes, native rlib 335,854 bytes, native C archive 62,626 bytes, helper 487,272 bytes and qualification driver 563,096 bytes.

## Performance

Wall-clock launch measurements were taken on the same 8 MiB runner with the optimized native adapter. Each cell gives median and min–max across 40 fresh processes after five discarded warmups. The direct lane includes spawning, input validation, evaluation, and output. The shell lane adds Bash initialization, registry dispatch and timeout supervision. Subtraction is a rough overhead comparison rather than an isolated measurement of Bash.

| Operation | Direct adapter (ms) | Through shell (ms) | In-process API, median and min–max (ns) |
|---|---:|---:|---:|
| Authority observe | 0.413 (0.358–0.494) | 4.712 (4.498–5.098) | 109.07 (108.45–116.81) |
| Condition evaluate | 0.402 (0.376–0.502) | 4.263 (3.994–4.803) | 8.80 (8.76–8.92) |
| Selector compare | 0.416 (0.390–0.477) | 4.382 (4.101–5.010) | 126.65 (126.04–131.87) |

The inputs were an inherited memlock observation, release prefix `6.8` against `6.8.12`, and single-architecture x86_64 and aarch64 selectors. In-process sampling used seven batches of 200,000 observations, one million condition calls and 200,000 comparisons of prebuilt selectors. The PASS 10 benchmark reused against the unchanged library and helper measured 114.87 ns in-process preflight and 0.7012 ms for preflight, helper, trivial exec and reap, versus 115.07 ns and 0.7013 ms in PASS 10. No performance equivalence claim rests on the small observed differences.
