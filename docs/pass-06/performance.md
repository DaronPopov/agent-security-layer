# Performance and footprint

Measured on Intel Core i7-11700, x86-64 GNU/Linux. The C probe used GCC 15.2.0 `-O2` and the release archive, with separate raw upstream and guarded adapter loops. The Rust probe used rustc 1.100.0 `-O` and the release rlib. It black-boxed operands and results. Each row uses three batches of one million calls with prebuilt equal strings of the indicated payload length. Results include loop and call overhead. Different executables and timing sources limit comparisons.

| Bytes per operand | Native leaf ns/op | C adapter ns/op | Safe Rust ns/op | First Rust call at size |
|---:|---:|---:|---:|---:|
| 3 | 3.92–4.14 | 8.02–8.63 | 8.79–9.62 | 299 ns |
| 32 | 4.17–4.21 | 9.16–9.34 | 9.95–12.05 | 122 ns |
| 255 | 9.19–9.25 | 16.57–16.88 | 17.82–18.98 | 241 ns |

First call is an observation after program start and operand construction. Only the first row is the first predicate call in the process. The C adapter's combined time includes validating the C string spans, and the upstream leaf timing isolates the comparison path approximately. There is no condition parser latency to measure. This is a small warm-run microbenchmark, without process startup, isolated core control or representative tree workloads.

GNU time measured 2,164 KiB peak RSS for the Rust probe. The predicate creates no heap allocations or operand copies. Probe setup and standard runtime are included in RSS. The native archive measured 50,156 bytes, up 3,760 bytes from PASS 05. The native-enabled Rust rlib measured 145,540 bytes and the linked Rust probe measured 4,539,152 bytes. The latter is a total for its specific harness and cannot isolate incremental linked footprint.
