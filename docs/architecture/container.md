# Container deployment contract

ASL's shipping image packages the native control worker, memlock helper, Bash and jq control/session code, and the pinned upstream operator and builder. Its entry point is the existing shell registry. It has no daemon, network listener, kernel integration entry point, installer, Docker client or socket. The shipping image has no qualification runner or fixtures. The separate qualification target adds the existing PASS 09 runner and its driver and known fixture. It exports an evidence tar stream from a bounded disposable tmpfs. No image is published by this repository pass.

The build is Linux amd64. It pins the base manifests, Dockerfile frontend, Rust toolchain, Ubuntu CA package, upstream source and CI BTF. The qualified package lane uses a byte-locked bundle acquired from signed Ubuntu archive metadata. Package names, versions, pool paths and SHA-256 hashes are in `container/*-debs.sha256` and `container/debs.urls`. Build stages check the whole transitive set before APT installs the local files with networking disabled. A missing or changed package fails the lane. The dated Ubuntu snapshot retry hit HTTP 503 and the acquisition deadline. It is not an automatic package fallback.

Use Docker Engine 29.1.3, Buildx 0.30.1, BuildKit 0.26.2, Python 3.14.4/zlib 1.3.1, jq, Git and curl to reproduce the measured host-side gate. Pick unused absolute output paths and keep the bulky evidence off Git.

```sh
container/prepare-packages.sh /absolute/asl-packages
container/reproduce.sh HEAD /absolute/asl-packages /absolute/new-evidence production
ASL_PRODUCTION_IMAGE=asl:pass131-production-release-1 container/run.sh production capabilities
```

The script takes one sealed Git input, runs three sequential no-cache solves without mutable cache mounts, and passes the same verified package blobs to each. Build-only host networking serves the pinned Git and remote build inputs. SOURCE_DATE_EPOCH is `1795522510`, the pinned Shirudo commit's committer time. The exporter requests BuildKit timestamp rewriting. On the measured classic Docker store the saved layers retained wall-clock mtimes, even though BuildKit fixed config timestamps. The release export therefore clamps mtimes in **each independently built archive** and verifies that content, ownership, permissions, link targets, device metadata, whiteouts and non-time PAX fields are preserved. It updates layer DiffIDs and derives a new config, loads each Docker archive under its own release tag, and emits a fixed gzip OCI archive. Raw Docker captures and diagnostics remain outside the image. Provenance attestations are not supplied by this classic-store lane. The verifier refuses to strip additional manifests.

The same gate accepts `qualification` as the fourth argument. The current pass exercised one normalized qualification image under the inherited 8/8 MiB negative control and the separately authorized 8/256 MiB lane. Its three-rebuild reproducibility remains unqualified. Select a locally built image with `ASL_QUALIFICATION_IMAGE` and run `container/run.sh baseline` or, only with explicit operator authority, `container/run.sh authorized-sweep`. Exit 26 preserves results for feasible budgets and signals a partial matrix.

Runtime uses a separate network namespace with no configured external network, UID/GID 10001, 512 MiB memory with no extra swap allowance, two CPUs, 128 PIDs, read-only root, all capabilities dropped, no-new-privileges and daemon-default seccomp/LSM. It uses Docker init and no user bind mounts. Only qualification receives the private 48 MiB noexec/nosuid/nodev tmpfs. The qualifier verifies inherited limits before PASS 09 admission. The ceilings are experimental and confer no production default.

Shirudo BSD-2-Clause terms and attribution ship under `/usr/share/doc/shirudo`. The compiled, dual-licensed libbpf implementation is carried under its BSD-2-Clause option, with source-derived copyright and SPDX notices in the image. Distro package copyright records remain under `/usr/share/doc`. The checked-in upstream checkout stays independently maintained. The same-host release archive matched across three measured production builds. Raw Docker build outputs, cross-host builds, offline builds and attestation reproducibility remain separate claims.

The image owns userspace files. Docker supplies namespaced procfs, sysfs and cgroup observations from the **shared host kernel**. BPF LSM, signed BPF support, kernel ABI/BTF compatibility, filesystem initialization, keyrings and attestation depend on a separately qualified target. Neither container qualification nor structural inspection establishes host enforcement. [Docker runtime options](https://docs.docker.com/reference/cli/docker/container/run/) · [PASS 13 qualification](../pass-13/final-report.md) · [PASS 13.1 reproduction](../pass-13-1/final-report.md)

## Concurrent one-shot workers

The ASL image includes a Tokio supervisor and its worker launcher. In-image `batch` runs several fresh adapter processes in the same container. The supervisor sets a hard and soft `RLIMIT_AS` on each adapter before exec. This bounds virtual address space, including mappings. Resident memory accounting remains at the container cgroup. The shipping launcher maintains its aggregate cap and confinement settings. The image needs no Docker socket or new runtime mount.

```bash
ASL_PRODUCTION_IMAGE=asl:packaged-batch container/run.sh production batch 2 128 \
  '["guard","compare-name","shirudo_bpffs_s","shirudo_bpffs_sb"]' \
  '["condition","evaluate","6.8","6.8.12"]'
bash tests/container_batch_image.sh asl:packaged-batch
```

The numeric arguments are max concurrent workers (1–8) and address space in MiB per worker (32–512). Up to 64 JSON argv arrays are accepted, with 8 KiB and 128 strings per job. The allowlist covers argv-only one-shot commands. Artifact stdin, sessions and CLI qualification stay outside batch routing. Successful schema-1 records are emitted in request order after the batch drains. Failed jobs emit diagnostics with a one-based position and cause nonzero exit. Each captured stream retains at most 4 KiB. SIGINT and SIGTERM stop admission and drain timed workers.

The operator-side batch mode remains available for actual per-worker cgroup memory accounting. It runs the same Rust supervisor on the host with an immutable production image ID as its first argument. Each task launches its own container with that memory cap, no additional swap, and the established confinement flags. The stock shared image has no writable cgroup delegation. Virtual address space and cgroup-accounted memory are distinct limits. Host cleanup requires an immutable container ID returned by successful creation and verification of the planned name and ownership label. Inconclusive ownership returns 76 and stops admission. [Workload preservation](workload-preservation.md)

```bash
cargo build --locked --manifest-path container/batch/Cargo.toml --target-dir target/container-batch
image=$(docker image inspect --format '{{.Id}}' asl:packaged-batch)
bash tests/container_batch.sh "$image"
```

Tokio supplies async child I/O and signal handling for the short-lived supervisor. The separate batch lockfile keeps the original ASL package independently buildable offline. The image build fetches checksum-locked batch crates, builds them with networking disabled, and includes the batch binary and crate licenses in the final image. Neither Cargo nor crate sources are required at runtime.

### Operator-delegated cgroup batch mode

`batch-cgroup` is an in-image mode for per-worker accounting with cgroup v2. Bash creates one leaf per worker, sets and verifies `memory.max` and `memory.swap.max=0`, and moves the child into the leaf before executing native ASL code. Tokio owns the worker slot until the helper exits. The helper uses Landlock to deny worker filesystem writes, including changing the cap or moving out of its cgroup. It classifies a confirmed cgroup OOM separately in diagnostics and removes the leaf on completion. The coordinator validates each successful command record and bounds pipe draining after the wrapper exits.

A delegated OCI deployment relies on external provisioning for aggregate containment. The in-image entrypoint checks the [v1 deployment envelope](../pass-18/deployment-contract.md) before starting the coordinator. The delegated parent must be exposed at `/sys/fs/cgroup`, with the initial process alone in its direct `supervisor` child. The aggregate controls must read back as 512 MiB, zero swap, two CPUs and 128 PIDs, and be unwritable by ASL. The operator owns runtime and image provenance and verifies the enclosing hierarchy and exclusive scope. The installed stock runtimes were verified to fail closed before dispatch.

```bash
ASL_DELEGATED_RUNTIME=runc \
ASL_PRODUCTION_IMAGE=asl:pass18-final-production-release-1 \
  container/run.sh delegated-batch 2 32 '["authority","observe"]'
```

This stock Docker control exits 69 before worker admission. The operator-side launcher preserves Docker’s existing init and mount configuration. The candidate profile requires separate provisioning of the private namespace and sole supervisor. The kernel enforcement path can be checked without changing the Docker daemon by running `bash tests/batch_cgroup.sh` in a user systemd session. That test provisions a disposable scope, verifies a 32 MiB cap and zero swap, checks that the protected worker cannot change its cap or migrate, triggers a real cgroup OOM, and verifies leaf cleanup. The standard production launch and the packaged address-space batch mode retain the shared 512 MiB container cap.

PASS 17 also requires zero swap on the delegated parent and observed memory headroom for every configured slot. The finite coordinator stops admission on signal, invocation deadline or unresolved resource ownership. See the [current batch admission, deadlines and exact recovery contract](../pass-17/contract.md).
