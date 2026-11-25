# Shirudo memory-lock analysis

## Pinned source

Both the operator CLI and `shirudo-build` call `harden_stdio()`, `log_init()` and `harden_self()` before option handling. The operator enters image state and calls the command only after hardening and dispatch resolution. The builder uses its own option handling after the same hardening routine. Even `version` and builder `--help` take the lock path. [Operator entry point](https://github.com/shirudo-dev/shirudo/blob/3dced1795c8772836f65e3efbcabd1f52f3de022/shirudo.c#L103) · [Builder entry point](https://github.com/shirudo-dev/shirudo/blob/3dced1795c8772836f65e3efbcabd1f52f3de022/tools/shirudo-build/shirudo-build.c#L205)

`harden_self()` resets personality, resets file-size and CPU-time limits, disarms interval timers, applies dump and privilege controls, clears core limits, and initializes OpenSSL and host lookup behavior. It then calls `mlockall(MCL_CURRENT | MCL_FUTURE)` and reports the errno on failure. Neither entry point uses `MCL_ONFAULT` or a smaller lock range. [Pinned hardening source](https://github.com/shirudo-dev/shirudo/blob/3dced1795c8772836f65e3efbcabd1f52f3de022/util/harden.c#L57)

Linux rounds the soft byte limit down to whole pages. With `MCL_CURRENT`, Linux v7.0 checks total mapped virtual pages against the page limit unless the process has `CAP_IPC_LOCK`. Some special mappings are excluded from the later locked-page accounting. `MCL_FUTURE` applies to new mappings, such as heap or stack growth; new mappings may fail after startup. RSS reflects resident pages. VmLck reflects locked mappings. VmSize tracks virtual address space, including mappings that may never contribute to VmLck. `CAP_SYS_RESOURCE` in the initial user namespace is relevant to raising hard limits. These two capabilities have different roles. ASL requests neither. [Linux v7.0 mlock implementation](https://github.com/torvalds/linux/blob/v7.0/mm/mlock.c#L698) · [Linux mlock semantics](https://man7.org/linux/man-pages/man2/mlock.2.html) · [Linux resource-limit semantics](https://man7.org/linux/man-pages/man2/getrlimit.2.html)

## Runner evidence

UID 1000, Linux 7.0.0-38-generic x86-64, 4 KiB pages, no permitted, effective or ambient capabilities. The runner inherited soft and hard limits of 8,388,608 bytes. Direct unmodified operator and builder executions reached the lock call and returned `ENOMEM`. A separate syscall trace delayed entry for 500 ms to sample the tracee's status without changing the syscall flags or return value.

| At lock entry | VmSize (KiB) | VmRSS (KiB) | VmLck (KiB) |
|---|---:|---:|---:|
| Operator `version` | 28,960 | 10,344 | 0 |
| Builder `--help` | 25,380 | 9,184 | 0 |

The trace and mappings match the Linux source's virtual-page ceiling check. Both mappings exceed 8 MiB before dispatch. These measurements describe the tested build and loader closure. Invocation size, dependencies and initialization can vary, and command-specific allocations or mappings after dispatch add demand. The inspected `upatch info` path allocates storage based on the artifact and output shape. A disposable, small C process under 8 MiB successfully applied the same lock flags and obtained five additional 1 MiB anonymous mappings before the next mapping failed with `EAGAIN`. That is direct kernel evidence about future locking in a different executable. No production CLI startup threshold or workload headroom was established. [CLI matrix](cli-qualification.md)
