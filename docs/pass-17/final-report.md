# PASS 17 execution ownership and bounded admission

**Partial qualification.** The invocation-scoped coordinator and Bash owners were consolidated. The stock shipping image still rejects delegated batches before dispatch, and no operator-approved writable delegation runtime was available. Host-scope cgroup tests and trusted fault-container tests supply separate evidence. No runtime was installed, and daemon and host enforcement settings were untouched.

## Baseline and changes

Started with clean main and origin/main at `b72b6557578d5d2dfc2d2411493818a80bdf0045`. The Shirudo checkout stayed pristine at `3dced1795c8772836f65e3efbcabd1f52f3de022`. Baseline and final were measured on Linux 7.0.0-38-generic x86-64 with the pinned Rust 1.100.0, jq 1.8.1, Docker 29.1.3 and Clang 21.1.8. The baseline ran 20 default and 61 native Cargo tests plus one doctest per lane. The PASS 16 canonical production image measured 148,550,702 bytes, and its batch binary was 1,015,592 bytes.

PASS 16 assigned cgroup and Docker names after acquisition had already begun. Its coordinator could wait indefinitely on a wrapper and refill slots ahead of a pending signal. Delegated admission checked a finite parent and supervisor membership without comparing worker budgets against observed free memory. PASS 17 preplans identities, adopts exact resources, separates unresolved cleanup from ordinary worker failure, polls cancellation before each admission and uses monotonic timeouts for direct owners. Delegated admission subtracts visible existing charges and checks worker ceilings plus headroom before dispatch. This uses 32 MiB fixed and 4 MiB per configured slot as policy margins. They are not measurements, kernel reservations or a guarantee against ancestor OOM.

The original ASL package and ABI remain unchanged. Tokio stays in its separate batch package with the same pinned lockfile and features. Cargo Audit scanned the 16 package entries against RustSec DB revision `b9b8a3c2cb1f2a3c76ab17a551193568c9f8b7a4` and reported no findings. Changed implementation paths are the batch Rust coordinator, wrapper and admission modules, the host Docker wrapper and the in-image Bash cgroup and worker helpers. The source LOC cap passed with the coordinator at 200 lines. [Ownership, budgets, and recovery](contract.md) · [Validation commands](validation.md)

## Qualification matrix

| Scope | Observed result |
| --- | --- |
| Core and batch build gates | 20 default and 61 native Cargo tests, one core doctest per lane and six batch Rust tests. Formatting, locked checks and builds, warnings-denied Clippy, LOC, ShellCheck and syntax passed. The batch package has no library doctest target. |
| Native and upstream | Seven sanitizer harnesses, 78 upstream cases, shell/session, 19 runner checks and loader regression passed. |
| Shipping and ordinary batch | The three production aliases passed shipping regression. The address-space lane passed packaged comparison, partial failure and a 32 MiB worker address-space check. The stock delegated command returned 69 with empty stdout. |
| Docker ownership and fixture | Verified twelve successful jobs with two overlapping workers, label-based cleanup, missing-image failure, mismatch, overlapping invocations, malformed and oversized streams, SIGSEGV, timeout, broken pipe, SIGTERM/SIGINT, suppressed queued admission and a fixture-injected unresolved status. Docker surviving-wrapper cleanup was tested after supervisor SIGKILL during execution. |
| Delegated host scope | 128 MiB finite parent and 32 MiB leaf, zero swap at the leaf, Landlock denial of cap changes and migration, no inherited writable cgroup FD in the tested worker, local OOM distinguished from ordinary SIGKILL, timeout, configuration failure and descendant-leaf cleanup. Discrete barriers exercised TERM after mkdir and during limit setup, signal during cleanup, collision and injected cleanup failure, and exact manual recovery after wrapper SIGKILL during setup and during execution. |
| Real delegated shipping | **BLOCKED.** Docker used systemd cgroup v2. Installed runtime names were runc, io.containerd.runc.v2 and NVIDIA. Stock shipping UID/GID 10001 sees a private root at `0::/`, with root-owned controls and cgroup2 mounted read-only. No approved runtime supplied a narrow delegated subtree. |
| Memlock | The 8 MiB negative matrix returned 26, with 50 failures at memory locking before dispatch. Expanded-budget history remains prior-pass evidence. |

Normal shipping still applies a 512 MiB aggregate cap, zero swap, two CPUs, and 128 PIDs. In a separate delegated host fault run, the parent was 128 MiB with the observed higher ancestors at `max`. A successful child measured 3,911,680 bytes in `memory.peak`. The parent peaked at 37,580,800 bytes with one OOM event and two OOM kills. This measurement includes the test's fault workload. Complete cgroup and process traces are under `/tmp/asl17`.

Unqualified cases include supervisor SIGKILL during acquisition, actual daemon-side late-create completion and failed transport cleanup, direct OS spawn failure through the shipping coordinator, interruption at every Docker setup transition, real in-container delegated ancestor pressure, and a stalled consumer during publication. The retained-pipe case is a deterministic Rust fixture. A stuck syscall or daemon can outlive escalation. Exact stopped-invocation recovery remains operator-driven.

## Reproduction and performance

Final sealed image tree `19d023c94d52970f17b8a26c62ccf64b20156c52`, source archive SHA-256 `3a1ede1d8df2b07d72aa93c51f1a9afc2e557f8a84430c60ab8af25d0f90b923`. Three independent no-cache solves per target used the same checksum-verified package bundle and strict canonical exporter. Each target matched all layer inventories, diff IDs, compressed blobs, config, manifest, index and full OCI archive across its three solves. Raw IDs differed.

| Target | Canonical image ID | Canonical OCI archive SHA-256 | Bytes | Build seconds |
| --- | --- | --- | ---: | --- |
| Production | `sha256:df9075fc5903a1af202cb6d0d508cd53fa0dd0d19a5d4f121d7b69f36c288b2a` | `dfcfa5882a31d175798de09e44f7c79db5b3986f4de085ca7d3105396ca92454` | 148,588,596 | 25.103 / 24.395 / 23.964 |
| Qualification | `sha256:3b452719d4edaf193cc26b1aa0ec18a37631f112058dc4f2dde6d84ddcc56dbc` | `2ead9cbe25b8c5eb516adde83e760a24dbd544c2b5b62a8cf56432007c903e08` | 149,175,944 | 24.817 / 25.489 / 24.086 |

| Solve | Production raw image ID | Qualification raw image ID |
| --- | --- | --- |
| 1 | `sha256:5bce34a5530558d92914629b93a1503c383f14f7078c1779ce76efbc411673dd` | `sha256:fd3fcda37cb0a4b5b6cb03e16013cabf6cacf63e6702d70090000f35277f92f1` |
| 2 | `sha256:94f31ec166b2b1d3cb377242318e3be75912d57ed5d7ae88997f880809d3d850` | `sha256:b17ac3591d5c769b311d1f3a7bbb0c60248deac995785c5d5a9d2c742ede9ff0` |
| 3 | `sha256:3f19a86eb094520b420e5be548cd55b775c4a1203975ac94ccffae57897198a1` | `sha256:eae5ff4ba3d3cc7c0adecda628b5d01b93a6df30f6fdfb416c7470948184ed56` |

Complete [production](production-identity.json) and [qualification](qualification-identity.json) identities are retained. The batch executable grew from 1,015,592 to 1,052,768 bytes. The control and memlock executables remained 509,200 and 487,224 bytes. Interim images were superseded after a Clippy correction. Thirteen PASS 17 interim tags and 2,283,601,920 bytes of their disposable archives were removed. Rebuild-stage caches were reclaimed by recorded per-solve IDs. Final images and evidence under `/tmp/asl17` were retained. Cross-host, fully offline and attested builds remain unqualified.

Benchmarks used separate 512 MiB shipping containers with the same two-CPU limit and 32 MiB address-space worker cap. Warm timings start a fresh supervisor inside a running container. Each warm lane used two warmups and ten recorded invocations of twelve offered requests. The mixed lane expects eleven successes and one failure. Cold timings used one warmup and five one-job launches. Units are milliseconds per invocation and successful jobs per second. The aggregate column is the container cgroup peak, including the supervisor and helpers.

| Lane | Samples | Median / p95 / max, ms | Good jobs/s | Aggregate peak, bytes |
| --- | ---: | ---: | ---: | ---: |
| sequential | 10 | 91.195 / 96.591 / 98.502 | 131.6 | 8,994,816 |
| 1 | 10 | 88.673 / 89.820 / 90.100 | 135.1 | 9,039,872 |
| 2 | 10 | 48.645 / 49.385 / 49.448 | 246.4 | 13,279,232 |
| 4 | 10 | 28.062 / 69.012 / 69.804 | 275.9 | 19,247,104 |
| 8 | 10 | 47.915 / 78.352 / 78.649 | 246.1 | 24,829,952 |
| mixed | 10 | 47.217 / 70.418 / 71.096 | 228.7 | 18,407,424 |
| cold | 5 | 131.143 / 135.503 / 135.929 | 7.6 | unmeasured |

The PASS 16 comparison was 135.8 sequential jobs/s and 134.0, 235.6, 219.1 and 207.9 for one, two, four and eight slots. These are distinct finite runs, and host and container timing variation matters. The raw final TSV is `/tmp/asl17/final-bench.tsv`. A qualification-only strace captured one host-test leaf from mkdir to membership-file open in about 6.8 ms and from mkdir to successful removal in about 45.2 ms, including tracing and the protected test workload. Standalone supervisor peak and separate distributions for jq input, native execution, cleanup, validation and publication were not isolated. Delegated shipping performance remains blocked. [Benchmark procedure](validation.md)

## Next qualification step

Provision an operator-approved OCI runtime with a single disposable, finite, zero-swap cgroup parent and direct `supervisor` child. Expose only that parent with writable controls while retaining the stock confinement settings. Run the shipping `batch-cgroup` path under that runtime with parallel success, mixed failure, scoped OOM, membership and FD tests, then verify exact cleanup and recovery. Finish the outstanding interruption and failure gates before claiming full qualification.
