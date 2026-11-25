# Memory residency

The separate 8 MiB diagnostic trials used the same command and fixture allowlist, unprivileged limit verification and sanitized loader environment. Each direct trace used `strace -e trace=mlockall -e inject=mlockall:delay_enter=180ms:delay_exit=180ms`. Delays provided time to sample procfs every 20 ms without replacing the syscall result. These direct probes are separate from the PASS 08 supervised matrix and excluded from startup timing.

| Command | Sampled max VmSize (KiB) | Sampled max VmRSS (KiB) | Sampled max VmLck (KiB) |
|---|---:|---:|---:|
| Version | 28,960 | 10,692 | 0 |
| Builder help | 25,380 | 9,396 | 0 |
| Known inspection | 28,960 | 10,688 | 0 |
| Malformed inspection | 28,960 | 10,536 | 0 |

All four traces saw `mlockall(MCL_CURRENT|MCL_FUTURE) = -1 ENOMEM`. Procfs samples include loader activity and the before/after syscall windows. Polling gives a lower bound on observed peak usage, and the failed lock gives no successful resident-memory profile. The observed virtual sizes agree with PASS 08 and are neither minimum approved budgets nor provisioning advice. Successful workload growth and locked-memory peaks are unqualified. [Raw traces and samples](evidence/residency.jsonl) · [PASS 08 lock analysis](../pass-08/memory-lock-analysis.md)

The disposable PASS 08 small-process experiment was rerun under the unchanged 8 MiB allowance. Its real `mlockall(MCL_CURRENT|MCL_FUTURE)` succeeded; five anonymous 1 MiB mappings succeeded and the sixth returned EAGAIN. A reproducer can call mlockall with these flags in a small dynamically linked C executable, then loop over 1 MiB private anonymous read/write mmap calls and touch one byte per mapping until failure. This independently confirms that future memory growth can fail under a finite budget, even when initial locking succeeds.
