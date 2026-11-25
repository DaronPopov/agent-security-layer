# Provisioning authority

The implemented backend uses inherited Linux limits. The runner refuses root and nonzero effective, permitted or ambient capability sets. The host session was UID/GID 1000 under a systemd desktop user service, without container detection, with 8 MiB soft and hard RLIMIT_MEMLOCK and no permitted, effective or ambient capabilities. The system and per-user managers both reported 8 MiB soft and hard defaults. The writable host cgroup v2 hierarchy had no finite memory.max on the recorded ancestors. The runner checks host MemAvailable and the headroom of each visible finite ancestor limit, requires the finite trial ceiling plus 64 MiB of available headroom, and rechecks before each coarse budget. The headroom estimate is sampled and reserves no memory.

A disposable unprivileged `prlimit --memlock=8388608:8388609 -- /usr/bin/true` returned EPERM. The runner exited 26 with typed `HardLimitInsufficient` rows for all unavailable budgets. Access to systemd's configuration or a Docker client supplies no authorization to create a privileged launch. Neither manager nor a container backend was used for execution provisioning.

For a future run, an authorized administrator can provide an approved one-shot **system** service that invokes the inherited backend with these property values. Substitute the approved non-root account and the absolute paths from the README invocation.

```ini
[Service]
Type=oneshot
User=APPROVED_NONROOT_USER
Group=APPROVED_NONROOT_GROUP
LimitMEMLOCK=8M:256M
NoNewPrivileges=yes
CapabilityBoundingSet=
AmbientCapabilities=
```

The configured principal needs read/execute access to ASL, the pinned CLI and loader files, write access to the parent of the new results directory, and readable procfs/cgroup v2 resource observations. Check `ulimit -Sl` and `ulimit -Hl` **inside** the authorized service. The default experiment expects 8192 and 262144 KiB. Run the qualification entry point in that same execution context. A per-user systemd unit cannot raise the hard limit beyond its manager's inherited ceiling. System service provisioning is an operator prerequisite and remained unexercised here. [systemd resource limits](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html#Process%20Properties)
