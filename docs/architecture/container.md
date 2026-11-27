# Container deployment

The Linux amd64 production image runs the same read-only shell and stdio session as a native checkout. The [Docker build guide](../install.md#docker) covers building, replacing and replaying images.

`container/run.sh production` uses UID/GID 10001, a read-only root, no-new-privileges, empty capability sets, a private cgroup namespace and no external network. It relies on the host's configured seccomp and AppArmor confinement and applies 512 MiB memory, zero swap, two CPUs, 128 PIDs and an inherited 8 MiB memlock ceiling. The separate qualification target writes its results from a bounded disposable tmpfs.

The container shares the host kernel. Live enforcement and mutation require separate qualification. Shirudo's license and attribution ship under `/usr/share/doc/shirudo`. The archive preserves the pinned package, loader and library inventories. [Qualification scope](../qualification.md)

## Concurrent one-shot workers

The ASL image includes a Tokio supervisor and its worker launcher. In-image `batch` runs several fresh adapter processes in the same container. The supervisor sets a hard and soft `RLIMIT_AS` on each adapter before exec. This bounds virtual address space, including mappings. Resident memory accounting remains at the container cgroup. The shipping launcher maintains its aggregate cap and confinement settings. The image needs no Docker socket or new runtime mount.

```bash
ASL_PRODUCTION_IMAGE=asl:local-production container/run.sh production batch 2 128 \
  '["guard","compare-name","shirudo_bpffs_s","shirudo_bpffs_sb"]' \
  '["condition","evaluate","6.8","6.8.12"]'
bash tests/container_batch_image.sh asl:local-production
```

The numeric arguments are max concurrent workers (1–8) and address space in MiB per worker (32–512). Up to 64 JSON argv arrays are accepted, with 8 KiB and 128 strings per job. The allowlist covers argv-only one-shot commands. Artifact stdin, sessions and CLI qualification stay outside batch routing. Successful schema-1 records are emitted in request order after the batch drains. Failed jobs emit diagnostics with a one-based position and cause nonzero exit. Each captured stream retains at most 4 KiB. SIGINT and SIGTERM stop admission and drain timed workers.

The operator-side batch mode remains available for actual per-worker cgroup memory accounting. It runs the same Rust supervisor on the host with an immutable production image ID as its first argument. Each task launches its own container with that memory cap, no additional swap, and the established confinement flags. The stock shared image has no writable cgroup delegation. Virtual address space and cgroup-accounted memory are distinct limits. Host cleanup requires an immutable container ID returned by successful creation and verification of the planned name and ownership label. Inconclusive ownership returns 76 and stops admission. [Workload preservation](workload-preservation.md)

```bash
cargo build --locked --manifest-path container/batch/Cargo.toml --target-dir target/container-batch
image=$(docker image inspect --format '{{.Id}}' asl:local-production)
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

Admission also requires zero swap on the delegated parent and observed memory headroom for every configured slot. The finite coordinator stops admission on signal, invocation deadline or unresolved resource ownership. See the [current batch admission, deadlines and exact recovery contract](batch-ownership.md).
