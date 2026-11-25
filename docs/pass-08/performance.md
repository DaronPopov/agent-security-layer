# PASS 08 performance

Optimized x86-64 GNU/Linux build, Rust 1.100.0, unprivileged runner. Rust figures are medians of seven loops using black-boxed inputs and results. A counting system allocator measured Rust allocations in the supervisor. The libc measurement used monotonic timestamps in a disposable process, restoring a 4 MiB soft limit between repetitions.

| Measurement | Time | Rust allocations per operation |
|---|---:|---:|
| Validated budget and operator policy construction | 1.65 ns/op | 0 |
| Pure evaluation, satisfied case | 1.25 ns/op, about 800 million/sec | 0 |
| Pure evaluation, adjustment case | 1.42 ns/op, about 704 million/sec | 0 |
| Current-process observation | 109 ns/op | 0 |
| Complete in-process preflight, including observation and policy | 115 ns/op | 0 |
| Configuration with read, set and verification read | 322 ns/op mean | C stack only |
| Preflight, helper, exec of true, capture and reap, inherited soft | 0.708 ms/op | 13 |
| Same with a 4 to 8 MiB soft-limit adjustment | 0.708 ms/op | 13 |

Construction and evaluation used four million iterations per loop. Observation and preflight used 200,000. Configuration used 200,000 timed sequences with reset outside the window. Full launches used 100 per loop and include process creation and polling. The observed adjustment delta is below this experiment's resolution. No caching or persistent service is used.

| Probe | First invocation (ms) | Warm median / p95 (ms) | Peak RSS (KiB) |
|---|---:|---:|---:|
| Direct operator version to failure | 2.891 | 2.810 / 3.458 | 12,172 |
| Direct builder help to failure | 2.424 | 2.420 / 3.095 | 10,980 |
| Rust preflight and trivial command benchmark process | — | — | 2,444 |

First invocation was the first timed execution in a batch with no page-cache eviction. The next 100 launches provided the warm sample. GNU time measured peak RSS in separate invocations. These timings cover failed native startup under the 8 MiB ceiling. Successful cold and warm startup were unavailable.

| Optimized artifact | Bytes |
|---|---:|
| ASL native C archive | 62,626 |
| ASL default Rust rlib | 97,754 |
| ASL native Rust rlib | 332,500 |
| Linked ASL helper | 487,256 |
| Rebuilt production operator CLI | 7,020,584 |
| Rebuilt production builder | 5,093,720 |

[Executable identities](cli-qualification.md)
