# PASS 16 invocation-scoped batch execution

**Partial qualification.** The production image qualifies the existing address-space batch mode and rejects stock Docker's nondelegated cgroup mode before dispatch. Host-scope tests qualify the cgroup helper on this kernel. Successful shipping-container execution with writable delegation is blocked by the lack of an operator-configured OCI runtime for that purpose.

## Baseline and implementation

Clean main and origin/main started at `3d4e83fd117ddf1fb7516cad507342d3fc25c140`. Shirudo remained pristine at `3dced1795c8772836f65e3efbcabd1f52f3de022`. Baseline and final core tests reported 20 default and 61 native tests plus one doctest per lane. The baseline image `abbc88403d05f0cc5f3f9e640467e9ea85619e25559351254e8bc1f7c6eb52f4` was 148,476,773 bytes in the Docker store. Its batch, control and memlock binaries were 946,248, 509,200 and 487,224 bytes respectively.

Before this pass, the Tokio invocation buffer admitted a maximum of eight requests at once, captured at most 4 KiB from each stream, and emitted successful byte streams without record validation. It waited on capture EOF with no post-reap deadline and wrote diagnostics while supervising. Bash already owned disposable Docker containers or cgroup leaves. The delegated entry point checked writability and memory-controller exposure, but did not verify a finite aggregate parent or supervisor membership. Existing one-shot and session mechanisms owned their original processes separately.

The updated coordinator validates successful records with jq, bounds post-reap pipe collection, and writes diagnostics and ordered partial results only after all active wrappers drain. The cgroup entry point verifies a finite parent and supervisor membership. The worker helper sets and verifies group kill-on-OOM and distinguishes local OOM evidence from a bare SIGKILL. Tokio remains in the separate batch package. The core has no dependencies. The batch enables `io-util, macros, process, rt, signal, time`; the new `time` feature supplies validation and collection deadlines. Both lockfiles and the upstream ABI inventory are unchanged. RustSec Cargo Audit scanned the batch lock containing 16 package entries and exited 0 with no findings reported. Advisory DB revision was `b9b8a3c2cb1f2a3c76ab17a551193568c9f8b7a4`.

Changed implementation paths are the batch Cargo manifest, coordinator and worker module, Bash registry and cgroup helper, and Docker license staging. Changed evidence paths include the batch/cgroup tests and benchmark harness, architecture documentation and this pass directory. [Execution and ownership contract](contract.md) · [Exact validation commands](validation.md)

## Qualification matrix

| Gate | Observed result |
| --- | --- |
| Core and batch builds | Formatting, locked check/build/test, Clippy with warnings denied, LOC, Bash syntax and entry-point ShellCheck passed. The batch's binary-only Cargo target had no doctests. |
| Upstream and native | Seven sanitizer harnesses, 78 pinned upstream unit and fixture cases, both shell tool/session lanes, 19 runner checks and loader regression passed. |
| Shipping container | All three production aliases passed the normal regression. Packaged batch verified address-space enforcement and independent failure handling. The stock cgroup mode returned 69 with empty stdout. |
| Separate-container batch | Twelve jobs at concurrency two produced twelve successes, with a peak of two active containers and twelve destroys. Invalid arguments, missing image creation failure, mismatch, simultaneous invocations and SIGTERM drain passed. A separate 32 MiB worker cgroup hit its memory ceiling with zero swap. |
| Synthetic worker and actual Docker wrapper | Malformed JSON, multiple records, incorrect command, stdout overflow, stderr overflow, SIGSEGV, timeout, SIGINT and stdout broken pipe passed. A valid sibling result survived failed jobs. No fixture containers remained. |
| Disposable delegated host scope | Verified finite 128 MiB parent with higher observed ancestor caps set to `max`, 32 MiB worker limit, zero worker swap, denied cap changes and attempted migration, no cgroup control descriptor in tested worker, failed configuration and leaf creation, ordinary SIGKILL, local OOM, timeout and descendant-leaf removal. A successful worker measured 3,817,472 bytes of cgroup memory peak. The aggregate scope peaked at 37,253,120 bytes during the fault matrix, with one OOM event and two OOM kills. |
| Delegated shipping container | **BLOCKED.** Docker uses systemd cgroup v2 and exposes stock runc and NVIDIA runtimes. The shipping container sees `0::/`, a read-only cgroup mount and root-owned controls when running as UID/GID 10001. Landlock setup succeeded in the stock envelope. There is no preconfigured safe delegation runtime. Host-scope evidence is separate. |
| Memlock negative control | 50 trials with 8 MiB soft and hard failed at memory locking before dispatch. Matrix exited 26. Expanded CLI qualification and live enforcement were outside this pass. |

The normal shipping probe observed 536,870,912 bytes aggregate memory, zero cgroup swap, 128 PIDs, `cpu.max=200000 100000`, no capabilities, no-new-privileges and default AppArmor/seccomp. Delegated CPU/PID constraints depend on the operator's runtime. The actual effective delegated-container limits and cross-invocation aggregate remain unmeasured. Deterministic interruption at each setup step, direct OS spawn failure, a retained pipe after wrapper exit, cleanup failure injection and SIGKILL recovery are unqualified. The console publication phase can still block on a stalled reader after workers have exited. See the contract for narrow scope recovery.

## Image reproduction

Three independent clean solves per target used the retained verified PASS 13.1 package bundle and unchanged canonical exporter. Sealed build tree `fe80f91a626e94629e46c7e01312f0e9d059aaa4`, source archive SHA-256 `b17e3c911d3682798ea36dc06ad45d4cca31a6ef032699b73b77fe566d9cb105`. Within each target, ordered layer inventories, diff IDs, compressed layer blobs, configs, manifests, indexes and full canonical OCI archives matched. Raw IDs differed. Source and final evidence files outside image inputs were added after sealing. An interim exporter failure exposed PAX path representation on a long crate-license path. The final package removed the registry directory component and retained license contents. An interim runtime test also identified missing Tokio timer activation, which was corrected before sealing.

| Target | Canonical image ID | OCI archive SHA-256 | Bytes | Build seconds |
| --- | --- | --- | ---: | --- |
| Production | `8e70b3135e726e0f36a881c4beb40cb089a9968d7dfb497bc456dcc9a594c187` | `b738b6af25b2fc03c69db988a0f42b485dc2a241a1e232eef5c42d554072bf33` | 148,550,702 | 24.163 / 23.355 / 26.087 |
| Qualification | `a38ac58c10871f5ffeb54d38c28ab347d2ea7aca72c9e336a3d53508d12476c5` | `d4f51bf72f9351a38f995a987aa50aa3a0c2294aa6626a4410f95ebc9025aa05` | 149,138,050 | 24.816 / 24.533 / 25.875 |

| Solve | Production raw ID | Qualification raw ID |
| --- | --- | --- |
| 1 | `d169902bd24fc0706ca0bb1859cb87283af3cfb572afc3b77c935da327f5a2ef` | `d8c0e8570e06e88d5a03bd2a256723e07e771933034f9c9d4f0ee1097adc5679` |
| 2 | `da10da09fa0988019b7ffa7a7f98d4363efa3c916c3c727cf48a22800b54c7f8` | `0ea8af9e7830959ae69b77a315cdfb726ae24a0d352c196979667e333ee69f17` |
| 3 | `5762e5693edeed8cc38b046bcbfe312ada2b738067c8908f526bc28ae69985ee` | `9eef167d599c68a7e7e2fa068eaa6a57e30583eb69301f15226733a9f00094b4` |

The final image's batch binary is 1,015,592 bytes, up 69,344. ASL control and memlock sizes are unchanged. The baseline image lacked a same-protocol build timing capture, so only final build times are reported. Qualification runner, fixture and driver are absent from the production image. Same-host clean-build evidence is in the [production identity](production-identity.json) and [qualification identity](qualification-identity.json). Offline image builds, cross-host builds and attestations remain unqualified. The initial failed raw tag and 379,512,832 bytes of its disposable archives were removed. Rebuild-stage caches from these solves were reclaimed by identified record IDs. Docker cache sizes are logical and may share storage. Prior project artifacts, final images and final evidence under `/tmp/asl16` were retained.

## Performance

Linux 7.0.0-38-generic, x86-64, 4 KiB pages. The 512 MiB container cap and two-CPU quota applied in every lane. The timed warm runs had two warmups, ten samples and 12 offered operations each. Cold startup had one warmup and five single-operation samples. All batch workers used the 32 MiB address-space lane. The warm scope starts a fresh supervisor each invocation inside an already running container. Both final Bash and Tokio lanes validate the same outcome and schema fields. The baseline Tokio path lacked the final schema validation. Values below are milliseconds per invocation and validated successful jobs per second over all recorded samples.

| Scope | Baseline median / p95 / max | Final median / p95 / max | Final jobs/s | Final aggregate peak, bytes |
| --- | ---: | ---: | ---: | ---: |
| Sequential Bash | 95.457 / 98.112 / 98.670 | 88.159 / 89.493 / 89.943 | 135.8 | 8,761,344 |
| Tokio 1 | 79.671 / 81.154 / 81.491 | 88.476 / 94.514 / 95.423 | 134.0 | 8,704,000 |
| Tokio 2 | 40.635 / 40.906 / 41.046 | 50.718 / 52.485 / 52.949 | 235.6 | 12,111,872 |
| Tokio 4 | 23.777 / 64.844 / 65.090 | 69.909 / 72.680 / 72.889 | 219.1 | 17,293,312 |
| Tokio 8 | 39.402 / 78.018 / 78.390 | 77.175 / 85.987 / 86.222 | 207.9 | 23,552,000 |
| Tokio 4 mixed | 23.665 / 66.128 / 66.300 | 30.372 / 69.852 / 69.893 | 246.8 | 17,551,360 |
| Cold Docker + Tokio 1 | 130.607 / 132.741 / 133.242 | 135.200 / 151.447 / 154.809 | 7.3 | unmeasured |

The eight-slot run stayed within the tested shipping envelope. Two slots gave the best throughput among the all-success final batch lanes in this sample. Aggregate peaks are cgroup accounting, not sums of RSS. Standalone supervisor peak, standalone image worker peak, setup/cleanup duration and worker startup were not isolated. Successful delegated-container performance was blocked. Raw measurements are `/tmp/asl16/baseline-bench.tsv` and `/tmp/asl16/final-bench.tsv`. The reproducible harness is `tests/benchmark_batch.sh`.

## Next qualification step

Provision one disposable, finite cgroup v2 parent through an operator-approved OCI runtime. Place the shipping supervisor in its `supervisor` child and expose only that subtree. Preserve the existing least-authority container settings. Then run the shipping image's `batch-cgroup` path for parallel success, failure, worker cap and OOM evidence, migration denial and exact subtree cleanup. Full delegated shipping qualification remains open until that run succeeds.
