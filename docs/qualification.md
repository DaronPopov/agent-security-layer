# Qualification and limits

| Area | Verified scope |
| --- | --- |
| Stock Docker | The read-only tools, sessions and address-space batch ran under the stock confined runtime with aggregate resource caps. |
| Delegated cgroup v2 | Stock Docker rejects deployment before dispatch. The dedicated operator profile remains blocked. Host-scope lifecycle tests exercised leaf limits, local OOM and exact cleanup. |
| Shirudo CLI memory locking | 8 MiB failed before dispatch. A finite 32 MiB hard limit supported five serial CLI workloads. Parallel CLI locking remains unqualified. |
| Protected workload coexistence | Five synthetic workloads retained correctness and met the predefined interference limits. At eight slots their throughput fell by 14.0–17.2% on the test host. |
| Image reproducibility | Three same-host clean solves matched each canonical image. Cross-host, offline and attested reproducibility remain unqualified. |
| Live enforcement and mutation | Separate qualification is required. |

The separate qualification image runs the finite memory-lock matrix and writes a tar stream. After [building the canonical targets](install.md#replay-canonical-oci-archives), run the baseline as follows.

```bash
ASL_QUALIFICATION_IMAGE=asl:pass131-qualification-release-1 \
  container/run.sh baseline > memlock-baseline.tar
```

Exit 26 is expected when the inherited 8 MiB ceiling leaves larger matrix points unavailable.

- [Deployment and memlock evidence](pass-18/final-report.md)
- [Workload preservation evidence and validation](pass-19/final-report.md)
- [Earlier pass records in Git history](https://github.com/DaronPopov/agent-security-layer/tree/89bdb873a471b8fed2c6728e549dd1b5e74ec544/docs)
