# Container deployment contract

ASL's shipping image packages the native control worker, memlock helper, Bash and jq control/session code, and the pinned upstream operator and builder. Its entry point is the existing shell registry. It has no daemon, network listener, kernel integration entry point, installer, Docker client or socket. The shipping image has no qualification runner or fixtures. The separate qualification target adds the existing PASS 09 runner and its driver and known fixture. It exports an evidence tar stream from a bounded disposable tmpfs. No image is published by this repository pass.

The build is Linux amd64. It pins the OCI manifests, Rust toolchain, Ubuntu package snapshot, upstream Git commit and CI BTF digests. Container-specific build evidence, executable hashes and verified loader paths are stored under `/usr/share/asl`. Build uses trusted network input with signed APT metadata and checked digests; runtime uses no network. The Docker daemon remains under operator control independently of ASL.

```sh
docker build --network=host --platform linux/amd64 -f container/Dockerfile \
  --target production -t asl:pass13-production .
docker build --network=host --platform linux/amd64 -f container/Dockerfile \
  --target qualification -t asl:pass13-qualification .
container/run.sh production capabilities
container/run.sh production artifact inspect < docs/pass-03/qualification/structural-java.upatch
container/run.sh production session
container/run.sh baseline > baseline.tar
# Run only under an explicitly operator-authorized larger finite envelope.
container/run.sh authorized-sweep > sweep.tar
```

The host networking flag is for build-time downloads on the qualification host. The default signed snapshot transfers stalled after resolving the metadata, so the measured builds used the following arguments on both target builds. Both stages check the resolved package inventory against the qualified SHA-256, including when mirrors are used. If the mirror versions drift, the build fails closed rather than producing a differently provisioned image.

```sh
--build-arg UBUNTU_ARCHIVE=http://us.archive.ubuntu.com/ubuntu \
--build-arg UBUNTU_SECURITY=http://security.ubuntu.com/ubuntu
```

APT verified signed release metadata and package hashes on the measured mirror path. The pinned snapshot mode retains HTTPS verification and signed APT verification. Runtime uses an independent network namespace with no configured external network. Operator authorization and Docker policy determine which envelope is actually set. The launcher uses UID/GID 10001, 512 MiB memory with no extra swap allowance, two CPUs, 128 PIDs, read-only root, all capabilities dropped, no-new-privileges, and daemon-default seccomp/LSM. It uses Docker init and no user bind mounts. Only the qualification target receives a private 48 MiB, noexec/nosuid/nodev tmpfs. Baseline requests 8/8 MiB and authorized sweep requests 8/256 MiB. The qualifier checks actual values before using the inherited-limit runner, which from there uses ASL admission and its disposable helper. Those ceilings are experimental. No image or command grants authority, and the results supply no production default. Exit 26 indicates a partial matrix because some configured budgets were unavailable. The tar stream remains available in that case.

Shirudo BSD-2-Clause terms and attribution ship under `/usr/share/doc/shirudo`. The compiled, dual-licensed libbpf implementation is carried under its BSD-2-Clause option, with source-derived copyright and SPDX notices in the image. Distro package copyright records remain under `/usr/share/doc`. The checked-in upstream checkout stays independently maintained. Fully reproducible input selection does not establish a bit-for-bit rebuild.

The image owns userspace files. Docker supplies namespaced procfs, sysfs and cgroup observations from the **shared host kernel**. BPF LSM, signed BPF support, kernel ABI/BTF compatibility, filesystem initialization, keyrings and attestation depend on a separately qualified target. Neither container qualification nor structural inspection establishes host enforcement. [Docker runtime options](https://docs.docker.com/reference/cli/docker/container/run/) · [PASS 13 evidence](../pass-13/final-report.md)
