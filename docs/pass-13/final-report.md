# PASS 13 production userspace qualification

Baseline main and origin/main were `dcf5276b182f2969918ab68a2b0d1bb0e906b07e`. Shirudo remained pinned and pristine at `3dced1795c8772836f65e3efbcabd1f52f3de022`. ASL's public Rust surface, the five hidden ABI symbols, shell registry, session behavior and operator qualification interface were preserved. The runner's fixed read-only matrix now includes operator help.

**Qualified for the tested container userspace.** The shipping control surface and the pinned production version/help, builder help and upatch inspection workloads completed under the authorized envelope. Live enforcement and broader production workloads remain unqualified. [Reproduction and deployment contract](../architecture/container.md) · [Host kernel readiness](kernel-readiness.md)

## Build and image provenance

Docker 29.1.3 and Buildx 0.30.1 used a rootful local daemon without user-namespace remapping, overlay2, systemd cgroups v2, and default seccomp/AppArmor on x86-64 Linux 7.0.0-38-generic. The host caller had 8/8 MiB memlock and zero permitted/effective capabilities. The Docker daemon is a separate operator authority. The image's amd64 Ubuntu 26.04 manifest is `sha256:0d5255be560e2d2ddcfbfda88549e9e815ef29e7cd7fc62183d5709e6e2963c6`. Its build-only amd64 Rust 1.100.0 manifest is `sha256:6014030547c3168bb80e700b7aaf653fbb92e5ac1e2712c49a1c9ec1beea49d8`.

The final build used signed Ubuntu mirrors after the snapshot transfers stalled. Build-time host networking was needed on this machine. The measured recipe locks each resolved package inventory by digest. The package provenance and exact package/version lists remain available in both images. The default recipe still selects the dated Ubuntu snapshot. No successful complete default-snapshot build is claimed.

| Local image | Image ID | Docker size, bytes | Gzip of docker save, bytes |
|---|---|---:|---:|
| asl:pass13-production | `sha256:847959c0a1e4f003d194dc1e7af33c7446f1c2ed1c7372a362612391b49f403f` | 147,646,548 | 62,524,985 |
| asl:pass13-qualification | `sha256:fa709b8dd1202ad9a2b8b02388eb0a315becf9d0231826a6f60fdf3133ab8e9c` | 148,228,497 | 62,799,358 |

Image gzip sizes are local transport estimates from `docker image save | gzip -n -1 | wc -c`, with no tarballs persisted. A separate no-cache production rebuild with the downloaded bases and mirrors took 31.791 s. Its four executable hashes matched the qualified image and its image ID differed. Final cached production and qualification builds took 0.396 s and 0.190 s. Neither image was pushed to an image registry.

The build used Rust 1.100.0, Cargo 1.100.0, GCC 15.2.0, GNU ld 2.46 and Ubuntu Clang 21.1.8. The upstream production Makefiles consumed the checked CI BTF. Runtime uses glibc 2.43 and interpreter `/lib64/ld-linux-x86-64.so.2`. Linked dependencies include OpenSSL 3.5.5, curl 8.18.0, elfutils 0.194, TPM2-TSS 4.1.3, LuaJIT, zlib and libgcc. The operator additionally links TPM2-TSS and LuaJIT compared with builder help's executable closure. Image `ldd` resolved 40 unique absolute paths across the four executables, with 25,532,104 bytes of resolved files, including the loader. No RUNPATH/RPATH was observed. The closure inventory digest is `65395fa448245ca9be5f5c7514f46f819ad73d403ed2e2bb044f4ac7ad3f80b7`. This verifies ELF linkage and the tested read-only behavior. TPM plugins and target facilities were not exercised.

| Executable | Bytes | SHA-256 |
|---|---:|---|
| shirudo | 7,020,496 | `f33009a65c05834a1add7473df37d9806e744c3846de7f830bdd2e9a02a486c1` |
| shirudo-build | 5,093,680 | `ef14c901cbe22fb341dcd5c59e51ea00a40f9153092cc46fcff7c3916c47fd98` |
| asl-control | 502,720 | `f117a4c1d71dfdda2d601746cc9a42bbd007aa1613cd8f0ad9ee2814b806bb55` |
| asl-memlock-exec | 487,032 | `4d26031f5563c45e6e243a2c37ce512782a66f55106d09be8f05e7197bcf1ec9` |

The qualification driver and both fixture identities were recorded with the runs. The help samples retain the first output line. The known fixture was the 704-byte Java artifact with SHA-256 `8a32dd593810a6bf859890d2a3a6c0066c5a9d301faa754eba53424bb4eee532`. Malformed input was the 11-byte string `bad upatch\n`. The shipping image omits the driver, fixtures and qualification scripts. Ubuntu's runtime resolves `timeout` to uutils coreutils 0.10.0. The container regression explicitly tested actual deadline and termination behavior on that implementation. Host gates also exercised the established host toolchain and shell surface.

## Authority and verified outcomes

The operator expressly authorized the 8/256 MiB Docker experiment. Actual limits in the baseline and expanded processes were 8,388,608/8,388,608 bytes and 8,388,608/268,435,456 bytes respectively. Both ran as UID/GID 10001 with all capability sets empty, no-new-privileges 1, seccomp mode 2 and `docker-default (enforce)`. The container cgroup reported 536,870,912 bytes memory maximum, CPU quota 200,000/100,000, and 128 PIDs. The shipping control check observed loopback only, read-only packaged files, absent Docker socket/compilers, and a denied hard-limit increase. Qualification mounted only its own 48 MiB tmpfs. The private cgroup namespace exposed its root; visible host system.slice had no finite memory.max when observed. No host settings or ceilings were changed.

The baseline authorized 50 trials at 8 MiB. Every helper confirmed the limit, after which the production executable exited 1 at memory locking with empty stdout and `hardening: cannot lock process memory: Cannot allocate memory` in stderr. The baseline returned exit 26 for the ten unavailable coarse budgets. The expanded lane returned 0 and ran 550 coarse plus 420 refinement trials. All 970 obtained admission and completed with a transcript. There were 380 lock failures and 590 positive dispatch classifications, including expected malformed rejections. No target exec failure, loader failure, trace attempt, timeout or output cap occurred in the recorded sweep. Syscall-level trace evidence is unavailable for the container lane. The startup classification uses the exact upstream diagnostic on failure and the documented command output on success.

| Workload | Last all-fail KiB | First all-dispatched KiB | Expected semantics at the passing endpoint |
|---|---:|---:|---|
| Operator version | 28,956 | 28,960 | Exit 0 with version and 64-hex version ID |
| Operator help | 28,956 | 28,960 | Exit 0 with operator help usage |
| Builder help | 25,376 | 25,380 | Exit 0 with builder help usage |
| Known Java upatch | 28,956 | 28,960 | Exit 0 with schema, Java/load and 704-byte size |
| Malformed upatch | 28,956 | 28,960 | Exit 1 with precise malformed-input diagnostic after dispatch |

Each endpoint represents ten identical classifications at 4 KiB granularity, for these binary digests, fixtures and runtime. These are observed startup and dispatch brackets. Only the listed fixture sizes and read-only command classes were qualified. Builder compilation, signing, verification grants, general memory workload requirements and live operations are outside the result. [Counts and timing by budget](trials-summary.tsv) · [Output samples](output-samples.json)

## Measurement and validation

The expanded run took 11.019 s wall time including Docker startup and bounded evidence streaming. In the ten 32 MiB trials per class, the median full ASL interval was 4.75–4.96 ms, including helper, startup and capture. Baseline cgroup memory started at 5,185,536 and peaked at 11,841,536 bytes. Expanded cgroup started at 4,907,008 and peaked at 29,392,896 bytes, leaving 507,478,016 bytes to memory.max at that observed peak. These counters include the runner and tmpfs; they are neither reservations nor per-command RSS. Per-production-command RSS was not measured. A separate idle session worker sample read 3,816 KiB RSS and HWM, with cgroup peak 10,379,264 bytes. The qualification archives were 276,480 bytes baseline and 4,925,440 bytes expanded.

Fresh container authority invocation was **128.0 ms** median (121.0–138.2, 20 runs after three warmups), including Docker create, start, attach and automatic removal with cached image layers. Condition evaluation inside an existing container took **0.453 ms** direct (0.429–0.502) and **4.227 ms** through one-shot Bash (4.036–4.935), 40 runs per lane after five warmups. The interior cgroup peak was 9,003,008 bytes. Warm attached session condition requests took **13.126 ms** (12.586–14.262, 40 requests across five connections, first request discarded in each). PASS 12 host measurements were 0.528, 4.461 and 13.450 ms respectively. The container samples use a different coreutils supervisor and include Docker attach for session round trips, so these timings do not establish a container speedup.

Shipping regression passed for help, native discovery, all four one-shot tools, malformed artifact, bounded and malformed session input, reset accounting/deadline, shutdown/EOF, timeout, SIGTERM cleanup, nested observation and runtime restrictions. No test containers remained. Default/native Cargo passed 20/55 tests and one doctest per lane. Formatting, warnings-denied Clippy, locked checks and builds, five sanitizer harnesses, 67 pinned upstream cases, 19 qualification checks, both shell tool/session feature lanes, Bash syntax and ShellCheck passed. No requested host gate was skipped. Container syscall tracing and live kernel enforcement were outside the executed lanes.

Tracked files increased from 168 to 179. Handwritten source grew from 61 files / 5,487 lines to 66 files / 5,778 lines. The Dockerfile is covered by the source cap, and the largest file remains 194 lines. Zero third-party Rust dependencies were introduced.
