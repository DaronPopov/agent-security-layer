# PASS 18 final report

**Partially qualified.** The production image rejects incompatible delegated batch environments before worker dispatch. Both image targets reproduced across three independent same-host clean builds. A 32 MiB finite hard limit was sufficient for the five serial Shirudo CLI qualification workloads, with an inherited 8 MiB soft limit and a verified per-child soft adjustment within the external hard limit. No installed stock profile supplied the required narrow writable cgroup layout inside the shipping image.

## Revisions and implementation

Started at `23357ee18558f78f543070bd7dd8604ad85fa643`. The final executable and image-input revision is `5451fd2ff358b294845c34a129ddd5c3f97c72c6`. The publication tip is the documentation and evidence commit containing this report. The sealed image tree is `763bafd6f2b175f4a6f17536942b03e282cafa8d` and the source archive SHA-256 is `a354a84c0e8c0fe005fbc3f9df593d0e54e766286c7bf33c1f7d1804cb4f2cfd`. Shirudo remained pristine at `3dced1795c8772836f65e3efbcabd1f52f3de022`.

The packaged delegated entrypoint checks exact finite aggregate readbacks and the local confinement and layout before invoking the existing coordinator. It acquires no authority. Rust APIs, native ABI, shell command names and arguments, session framing, batch ordering and exit 76 ownership handling were preserved. The production address-space path uses the existing Docker envelope. Core remains dependency-free and Tokio remains confined to the batch package.

## Qualification matrix

| Scope | Result |
| --- | --- |
| Shipping image and ordinary batch | Qualified for the exercised stock regression and address-space workloads. UID/GID 10001, empty capability sets, no-new-privileges, read-only root, private networking and cgroups, seccomp mode 2, AppArmor enforcement, finite limits and zero swap were observed. |
| Delegated admission | Stock runc, io.containerd.runc.v2 and NVIDIA each returned 69 with empty stdout. The path-escape negative also returned 69. |
| Worker ownership and failure regression | Passed in the existing Docker-owner and disposable systemd-scope lanes. Scope evidence includes OOM, Landlock, signal and exact recovery. |
| In-container delegated runtime | Blocked. No operator-owned writable parent with the required namespace view, direct supervisor child and protected aggregate files was available. Real delegated concurrency, resource isolation and OOM attribution remain unqualified. |
| Shirudo CLI | 8 MiB negative preserved. The smallest reproducibly sufficient observed soft limit was 25,380 KiB for builder help and 28,960 KiB for version, operator help, known inspection and malformed rejection. 32 MiB was the first all-successful coarse point for expected outcomes. |
| Build, source and dependency gates | Required tests, sanitizer and established upstream suites, shell, loader, Cargo and batch inventory checks passed. |
| Image identity | Three clean no-cache solves per target matched the canonical layer inventories, uncompressed layer digests, compressed blobs, config, manifest, index and full OCI archive. |

## Resource envelopes

| Lane | Before | After |
| --- | --- | --- |
| Stock production | 512 MiB memory, zero swap, two CPUs, 128 PIDs, 8/8 MiB memlock | Same observed envelope. |
| Proposed delegated production | No qualified envelope | Local v1 checks and versioned requirements. Shipping delegated runtime remains blocked. |
| Separate serial CLI experiment | Existing 8/8 MiB negative and historical expanded testing | Repeated 8 MiB soft and six finite inherited hard ceilings through 256 MiB. Individual trials verified their adjusted soft ceiling within the inherited hard limit. 32 MiB is qualified for the serial fixtures only. |

[Memory-lock results](memlock-qualification.md) include latency, syscall outcomes, peak locked and resident samples, and cgroup accounting. [Performance](performance.md) records the shipping address-space benchmark. Delegated performance and parallel CLI memory-lock headroom remain unresolved.

| Target | Canonical image config | Canonical OCI archive SHA-256 |
| --- | --- | --- |
| Production | `sha256:93792f2c4453d9fa3e711945a7b0192c802aa1ab245bc3190046b89efcbdc5f7` | `36b51556874dd1ebeae58c47c115ba1c4e97b3a9585457ceaae058547ee7ecbf` |
| Qualification | `sha256:1f50ca08b060018152e699ff1f9e2a4b83c9afd8f0c0a1378d39f896a99c4459` | `eb53332e3fef62b5999a80e7139915fa051b8b927ead19bb78de4d00887d349d` |

[Production identity](production-identity.json) · [Qualification identity](qualification-identity.json) · [Runtime profile](runtime-profile.json) · [Evidence manifest](evidence-manifest.json) · [Validation](validation.md)

All run containers and disposable test scopes were removed or exited. Final images, archives, verified packages and logs under `/tmp/asl18` were retained. Final images were loaded locally. No image registry publication, cross-host reproducibility, offline qualification, attestation or live kernel enforcement is claimed. No runtimes were installed and no persistent host policy or daemon configuration was changed.
