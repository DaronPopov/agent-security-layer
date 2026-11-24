# Performance and footprint

Local optimized probes used one structurally valid BPF load fixture with a 176-byte attachment block. For larger inputs, the probes appended initialized trailing bytes beyond all declared regions. Each timing used three batches of 250,000 calls, with warm path elapsed time divided by call count. First-call latency was measured inside main after staging input. These measurements compare input storage sizes with fixed section layout and are not a large-metadata scaling experiment.

| Snapshot bytes | Native container only, ns/op | Raw attachment via Rust, ns/op | Composed Rust API, ns/op | First composed call, ns | Peak composed process RSS |
|---:|---:|---:|---:|---:|---:|
| 584 | 29.3–31.5 | 42–43 | 76–90 | 1,108 | 2,292 KiB |
| 262,144 | 28.0–28.3 | 43 | 78–80 | 1,171 | 2,596 KiB |
| 4,194,304 | 28.6–29.0 | 42 | 78–79 | 1,341 | 6,260 KiB |

The C and Rust probes are separate executables. Times include normal call and loop overhead and were not adjusted by subtraction. Large buffers were touched before timing. The parser reads selected ranges, so flat time with trailing padding does not predict real section traversal cost. Attachment timing is consistent with PASS 04's 42–45 ns small-fixture result. Subprocess comparison remains blocked.

The artifact buffer transfer and inspection each copy zero whole artifact bytes. The container parser reads small fields into locals and owns no heap. This fixture's attachment parser makes one native array allocation and releases it. RSS covers the full process and touched input memory, not incremental allocator overhead.

| Release artifact | Bytes |
|---|---:|
| Native archive | 46,396 |
| Native-enabled Rust rlib | 130,358 |
| Linked Rust benchmark executable | 4,527,624 |

The archive is 3,072 bytes larger than PASS 04 on this host. The linked benchmarks use different harnesses, so their executable size difference does not isolate incremental linked cost.
