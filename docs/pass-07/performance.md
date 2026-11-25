# Selector performance and footprint

Optimized Rust probe on Intel Core i7-11700, x86-64 GNU/Linux. The first column is the first comparison per fixture after construction. Only the wildcard row is the first selector comparison of the process. Warm ranges span three timed batches, with 100,000 iterations for small cases and 500 for larger cases. Results include call, decoding, allocator and comparison overhead. Construction measures producing and dropping one Rust selector from prebuilt inputs.

| Workload | First compare | Warm compare | Construct |
|---|---:|---:|---:|
| Both wildcard | 5.49 µs | 116–126 ns | 20 ns |
| One shared architecture | 474 ns | 123–126 ns | 21 ns |
| Two disjoint lists with 16 alternatives | 2.79 µs | 697–701 ns | 125 ns |
| Five categories, 16 keys/map, full traversal | 256 µs | 208 µs | 55 µs |
| Five categories, 64 keys/map, full traversal | 983 µs | 902–904 µs | 216 µs |
| Large pair, architecture excludes early | 711 µs | 578–580 µs | 216 µs |

Full traversal uses 16 alternatives and strings at the byte limit, reversed map key order, and the shared alternative last. The early-exclusion case replaces the right architecture list with one incompatible value. Materialization and duplicate checking still dominate part of the cost. Map-free workloads issue zero native allocation requests; both populated maps on both sides issue four requests. The Rust construction has a separate fallibly growing vector. Peak benchmark process RSS was 4,508 KiB, including setup data and standard runtime.

Release sizes were 60,418 bytes for the native archive, 188,442 bytes for the native-enabled rlib, and 4,558,384 bytes for the standalone Rust benchmark ELF. The native archive adds 10,262 bytes over PASS 06. Differing probe harnesses prevent isolating an incremental executable size. These are single-host measurements over specific synthetic declarations.
