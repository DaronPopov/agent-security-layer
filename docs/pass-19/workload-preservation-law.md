# Workload preservation law

The [permanent architectural invariant](../architecture/workload-preservation.md) separates protected application resources, ASL execution resources, deployment authority and explicitly authorized mutation targets. Execution must fail closed when the boundary cannot be established. A discovered target, an idle CPU or an apparently free byte grants no permission to act.

The new Docker cleanup constraint requires a successful acquire that returned the exact immutable ID. A matching planned name and label alone leave ownership unresolved. Exit 76 and stopped admission are retained.

The coexistence lanes measure the consequences of bounded ASL execution on independent synthetic workloads. Hardware, scheduler and kernel-global interactions require their own qualification even when ASL-owned resources remain within bounds.
