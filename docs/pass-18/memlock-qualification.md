# Finite memory-lock qualification

PASS 09 reproduced failure at the unprivileged 8 MiB inherited limit. PASS 13 used an externally provisioned 256 MiB hard ceiling and established page-scale brackets. PASS 18 repeated the expanded matrix with the final qualification image and separately provisioned each candidate hard ceiling. The original 8/8 MiB negative control returned 26, with 50 startup lock failures, zero dispatches and larger points unavailable.

The expanded matrix inherited 8/256 MiB soft and hard. It ran 550 coarse and 420 refinement trials, with 380 startup lock failures and 590 confirmed dispatches. Version, help, builder help and known inspection exited 0 after dispatch. Malformed input reached dispatch and returned the expected exit 1. A failed lock also exited 1, with the startup diagnostic and without command output. [Full expanded matrix](evidence/final-sweep-trials.tsv)

| Workload | 10/10 lock failure, KiB | First 10/10 dispatch, KiB | Median ASL interval at 32 MiB, ms |
| --- | ---: | ---: | ---: |
| Version | 28,956 | 28,960 | 4.993 |
| Operator help | 28,956 | 28,960 | 5.171 |
| Builder help | 25,376 | 25,380 | 4.524 |
| Known inspection | 28,956 | 28,960 | 4.979 |
| Malformed inspection | 28,956 | 28,960 | 5.007 |

The operator launcher provided each finite inherited hard ceiling below and set its initial soft limit to 8 MiB. The existing admission helper verified the requested child soft limit before exec. Separate exact-budget diagnostic trials used equal soft and hard limits. The tracer delayed syscall entry and return while preserving the syscall result.

| Hard ceiling, MiB | Coarse confirmed dispatches out of 50 | Exact-budget mlockall | Max sampled VmLck / VmRSS, KiB | Untraced lane cgroup peak, bytes |
| ---: | ---: | --- | ---: | ---: |
| 8 | 0 | ENOMEM | 0 / 11,856 | 9,945,088 |
| 16 | 0 | ENOMEM | 0 / 11,776 | 12,242,944 |
| 32 | 50 | Success | 28,924 / 28,936 | 24,641,536 |
| 64 | 50 | Success | 28,924 / 28,936 | 25,595,904 |
| 128 | 50 | Success | 28,924 / 28,936 | 26,775,552 |
| 256 | 50 | Success | 28,924 / 28,936 | 27,742,208 |

At 32 MiB, builder help sampled 25,344 KiB locked and 25,356 KiB RSS. Procfs peaks are sampled lower bounds. The aggregate cgroup peaks include the qualifier, helpers, tmpfs and charged pages. The separate 32 MiB trace lane peaked at 25,444,352 bytes in the aggregate. [Latency and exit records](evidence/memlock-latencies.tsv) · [Syscall and residency samples](evidence/memlock-syscalls.tsv) · [Archive status, counters and digests](evidence/memlock-archives.json)

32 MiB is sufficient for the five tested serial classes in the observed 512 MiB container. It provides 3,808 KiB above the highest observed one-page threshold. The default production allowance remains 8/8 MiB. A concurrent CLI allowance remains unresolved. Independent limits do not reserve aggregate memory. Live kernel enforcement remains unqualified.
