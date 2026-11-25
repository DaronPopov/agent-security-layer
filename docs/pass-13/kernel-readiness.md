# Host kernel readiness

Observation only on Linux 7.0.0-38-generic, x86-64, and Docker's default confined runtime. No live kernel operation or privilege grant was attempted. The build-time CI BTF is a compiler input. It says nothing about the host's ability to load an equivalent signed program.

| Required by pinned Shirudo for live operations | Observed | Qualification |
|---|---|---|
| bpf-next signed-loader ABI, signatures and matching target BTF/ABI | Host vmlinux BTF is readable. Host BTF/UAPI lacked the signing definitions needed by the pinned build in PASS 03. The validated build uses the pinned CI BTF. | Host compatibility unqualified |
| BPF syscall/JIT, BPF events, BPF LSM configured and active | Host config has BPF syscall, JIT, BPF events and BPF LSM enabled. Securityfs lists active LSMs without `bpf`. | Active BPF LSM missing |
| Ftrace/trampoline and cgroup hooks | Direct-call ftrace and cgroup BPF compile options observed. No behavior invoked. | Runtime compatibility unknown |
| Target authority and namespaces | Upstream init requires root on the target, and its live mechanisms depend on BPF/kernel authority. Runtime uses non-root UID/GID, no capabilities, private PID/mount/cgroup/network context and default seccomp/AppArmor. | Outside this envelope |
| Kernel-managed BPF pins, securityfs, trusted keyrings and state mounts | Host bpffs and securityfs exist. No host BPF/security filesystems or state mounts were supplied to the qualification container. | Pin, keyring and state operations untested |
| Signed certificates and dm-verity runtime/config images, loop/ext4 and xattr support | Host config has X.509 parser, system data verification, verity signature checking and modular ML-DSA. No keys, images, devices or writable target state supplied. | Target trust and filesystem prerequisites unqualified |
| TPM 2.0 and TCTI, a qualified quote/IMA chain where used | Host Kconfig has TPM support and IMA. No `/dev/tpm*` nodes were observed by the runner. No TPM device mounted or quote attempted. | Attestation unqualified |

A separate disposable VM with the pinned tested kernel and explicitly authorized provisioning is the appropriate future integration boundary. A container shares the host kernel. Grants that permit BPF or other host-kernel changes are consequential even when issued to a container. [Pinned upstream system requirements](https://github.com/shirudo-dev/shirudo/blob/3dced1795c8772836f65e3efbcabd1f52f3de022/Documentation/operate/plan/system-requirements.rst)
