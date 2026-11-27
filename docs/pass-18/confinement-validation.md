# Confinement and negative validation

The production shipping regression verified the stock image under the existing Docker envelope. The host inventory separately read aggregate resource settings and observed the mount, namespace, capability and LSM state from inside. The stock runtime selectors each rejected delegation before dispatch. An explicit path outside the v1 canonical mount was rejected before lookup or dispatch.

| Negative case | Current evidence |
| --- | --- |
| Missing or read-only delegation | Final production image across the three stock Docker runtime names. |
| Noncanonical cgroup path | Final production image, exit 69 with no result stream. |
| Unbounded aggregate memory and insufficient headroom | Disposable host scope and coordinator admission checks. Exact readback and writable-control rejection also passed in a regular-file logic fixture. |
| Wrong membership, nonzero swap, missing required controllers and unexpected capabilities | Local checks are present. A compatible disposable shipping subtree for isolating these failures remains unavailable. |
| Insufficient memlock for Shirudo startup | Retained qualifier baseline returned 26. All 50 eligible launches failed during startup and none reached dispatch. Separate traces showed ENOMEM. |
| Live delegated worker migration, parent ceilings and descriptor isolation | Host fixtures only. Equivalent real shipping tests remain blocked. |

The standalone trace lane mounted the single host strace binary and three resolved libraries read-only, with stock seccomp/AppArmor and no additional capabilities. Its delayed syscall samples are separate from timing trials. The production image and launch profile contain no trace mounts.
