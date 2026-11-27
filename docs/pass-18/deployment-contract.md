# Deployment envelope v1

[Requirements](deployment-requirements.json) define the immutable inputs to the delegated batch entrypoint. The [runtime profile](runtime-profile.json) binds the provisional runtime topology to the production manifest and config. The separate image identity files record how those digests were produced. The [evidence manifest](evidence-manifest.json) records observations and their provenance.

The packaged `batch-cgroup` path checks the local envelope before it starts the coordinator. It checks the canonical cgroup path, cgroup v2 writable directory, UID and GID, capabilities, no-new-privileges, seccomp mode, AppArmor label, root mount, visible network interfaces, conventional Docker socket paths, inherited limits, membership, controllers and the initial supervisor-only layout. It rejects writable parent files outside the delegation allowlist and checks exact readbacks of the four aggregate controls. Exit 69 and a stable diagnostic identify a missing or incompatible requirement. The coordinator then applies existing memory admission arithmetic, including observed charges and the fixed and per-slot margins.

| Outcome | Meaning |
| --- | --- |
| Satisfied | The relevant local check completed and matched its requirement, or the external test established the stated property in its declared scope. |
| Unsatisfied | The available observation conflicts with the requirement. The local check rejects before dispatch. |
| Unavailable | A required facility or observation is absent. The local check rejects before dispatch. |
| Unresolved | Evidence outside the container is insufficient, including for the dedicated profile as a whole. Operator qualification must remain blocked. |

A successful local observation cannot authenticate the runtime binary, measure hidden ancestors, prove host-side namespace exclusivity or identify the exact installed seccomp filter. The operator must bind those facts to the same process and invocation before accepting a deployment. The in-image capability and mount checks narrow the contract but grant no rights.

The delegated ASL batch path requires the 8/8 MiB inherited envelope of the existing ASL worker profile. Those workers run `asl-control`. The distinct Shirudo CLI qualification uses finite external hard ceilings and controlled fixture commands. Its measurements apply to that lane only. See [memory-lock qualification](memlock-qualification.md).
