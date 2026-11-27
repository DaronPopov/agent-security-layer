# Workload preservation

**ASL shall not acquire, consume, modify, or release resources belonging to protected production workloads except through an explicitly authorized and independently qualified operation.**

| Domain | Authority and ownership |
| --- | --- |
| Protected workload resources | Application owners control process lifetimes, executable and application state, and cgroup reservations or limits. Protected scopes lie outside the ASL-owned hierarchy. |
| ASL execution resources | ASL consumes only the execution budget the operator assigned. It can acquire and release individually verified worker resources within that boundary. |
| External deployment authority | A trusted operator provisions the runtime, cgroup, namespace and limits and verifies host-side exclusivity. No agent or ASL worker gains this authority. |
| Explicitly authorized mutation targets | A separate policy must authorize a specific target, operation, artifact and window. Identification, inspection and execution admission confer no mutation authority. |

A resource observation describes a point in time and conveys neither ownership nor a reservation. ASL refuses execution when the required execution boundary cannot be established. Ownership must be confirmed before cleanup. A matching name and annotation are evidence for verification. A successful acquisition is needed to establish ownership.

Resource containment limits direct consumption and changes to resource controls. Workload preservation also requires independent correctness and availability evidence under coexistence. Hardware shares caches, memory bandwidth and other paths. Kernel-global effects, scheduler contention and application timing require separate measurement and operator policy. Mutation safety depends on application state, active execution consistency and a separately qualified mutation procedure. [Execution authority](authority.md) · [Candidate OCI provisioning](../pass-19/provisioning-contract.md) · [Future mutation qualification](../pass-19/mutation-safety-contract.md)
