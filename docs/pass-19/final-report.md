# PASS 19 final report

**Partially qualified.** The protected synthetic workloads remained correct and within the interference limits set before testing. Actual shipping-container cgroup delegation remains blocked on explicit operator authorization and qualification of the dedicated runtime launcher. The stock image still refuses delegated execution before dispatch.

## Revisions and implementation

Started at `4e4575746ef25be77685897f7d8c97a067d6a016`. The final implementation revision is `66d019a5bd16b57915668015fdfc090035edd6dd`. The publication tip is the documentation and evidence commit containing this report. Shirudo stayed pristine at `3dced1795c8772836f65e3efbcabd1f52f3de022`. Rust 1.100.0, edition 2024, the dependency-free core, separate Tokio package, public and native interfaces, shell and session contracts, batch ordering and status meanings were preserved.

The permanent [workload preservation law](../architecture/workload-preservation.md) separates execution resources, protected workload resources, external deployment authority and explicitly authorized mutation targets. The host Docker wrapper now requires an immutable ID from successful creation before removal. New run, workload and analysis programs exercise coexistence outside both shipping images. No privileged provisioning tool or mutation primitive was added.

## Qualification

| Area | Result |
| --- | --- |
| Installed runtime | Inspected runc normal and rootless templates, existing systemd user scopes and containerd access. The candidate requires a privately staged aggregate-rooted namespace and a protected system-managed parent. System containerd RPC and system provisioning were unavailable to the caller. |
| Shipping confinement | Stock Docker preserved UID/GID 10001, empty capability sets, no-new-privileges, read-only root, private network and cgroup namespaces, seccomp and AppArmor. The finite 512 MiB, two-CPU and 128-PID envelope and zero swap were retained. The three stock runtime selections rejected delegation with 69 and empty stdout. |
| Protected computation | Five independent scopes, 33 trials, 28,576,375 timed operations and zero oracle failures, unexpected exits, deadline misses or protected OOM observations. The protected identities and ceilings remained unchanged. |
| Interference | Every lane and workload met the declared synthetic thresholds. At eight configured slots, protected throughput fell by 14.0–17.2%. Recovery reached 97.3–99.5% of baseline across the five workloads. |
| ASL throughput | Eight slots delivered 202.8 jobs/s standalone and 132.1 beside protected workloads. Four slots delivered 138.4 jobs/s beside protected workloads. Rate covers the timed Docker exec invocations and verified good jobs. |
| Failure containment | Worker-local OOM and sibling survival passed in an isolated host scope alongside protected computation. Stock cancellation returned 143 and suppressed results. Both matching and missing-label Docker collisions returned 76 while the independently owned container stayed running. Existing stop-admission and exact recovery regressions passed. |
| Memlock | Reconfirmed the 8 MiB negative, 25,380 KiB builder threshold, 28,960 KiB operator threshold and all five serial workload classes at 32 MiB. Parallel CLI locking remains unresolved. |
| Reproducibility | No image-consumed files changed. Verified all six retained PASS 18 canonical archives and loaded image identities. The deployment proposal and raw evidence are hash-bound in this pass. |
| Future mutations | Architectural prerequisites specified separately. Live application or kernel mutation was outside the run. |

The retained canonical archive SHA-256 values are `36b51556874dd1ebeae58c47c115ba1c4e97b3a9585457ceaae058547ee7ecbf` for production and `eb53332e3fef62b5999a80e7139915fa051b8b927ead19bb78de4d00887d349d` for qualification. The candidate profile binds the production manifest and config with the v1 requirements digest. This records declared expectations rather than observed dedicated runtime state.

No runtimes were installed or persistent host policy, daemon settings or protected workload limits changed. Test-owned scopes, Docker containers and fixture resources were removed. Raw run artifacts, generated runc template probes and logs are retained under `/tmp/asl19`. The PASS 18 images and package archives were retained.

[Provisioning contract](provisioning-contract.md) · [Interference](interference-analysis.md) · [ASL performance](performance.md) · [Failure containment](failure-containment.md) · [Validation](validation.md) · [Evidence manifest](evidence-manifest.json)
