# Authority law

**A declared requirement is not authorization to satisfy it.**

1. The operator authorizes the budget and any soft-limit increase within the OS-granted envelope. Neither a declarative budget nor agent input can grant authority or increase the hard ceiling.
2. ASL observes the applicable limits, compares the requirement with that observation, and admits only when the allowance already suffices or the operator authorized an eligible adjustment. Missing or inconsistent observations and insufficient authority fail closed.
3. The disposable helper checks inherited values, applies only the authorized soft-limit change, preserves the hard limit it received and verifies the final pair before target exec.
4. Shirudo performs its startup hardening and any authorized operation. The kernel enforces resource limits and native controls.

Requested values, observations, admitted plans, verified configuration, and completed transcripts are separate states. An admitted plan establishes neither target exec nor successful native hardening. A completed process has an exit status, and any command-specific startup or dispatch evidence must be interpreted independently. Resource admission supplies no deployment authorization.

Structural artifact observations establish parsed declarations. Selector `NotProvenDisjoint` establishes absence of a proven exclusion. Neither result licenses an operation. Memlock is the core admission mechanism. The separate batch coordinator checks delegated memory headroom against its execution contract. The empirical evidence qualifies observation and child configuration under an inherited hard limit. PASS 18 qualified finite startup limits for five serial CLI workloads. Parallel CLI provisioning remains open. [Memory-lock evidence](../pass-18/memlock-qualification.md)

The private native boundary has nine item-local unsafe overrides and seven ABI functions. Digest normalization checks the representation of a caller-supplied value. Guard name comparison applies Shirudo’s name truncation rule to caller-supplied strings. No resource API exposes native pointers. [Guard ABI safety](https://github.com/DaronPopov/agent-security-layer/blob/89bdb873a471b8fed2c6728e549dd1b5e74ec544/docs/pass-15/contract.md) · [Digest ABI safety](https://github.com/DaronPopov/agent-security-layer/blob/89bdb873a471b8fed2c6728e549dd1b5e74ec544/docs/pass-14/contract.md) · [Shirudo ABI safety](../pass-07/abi-safety.md) · [Memlock ABI decision](https://github.com/DaronPopov/agent-security-layer/blob/89bdb873a471b8fed2c6728e549dd1b5e74ec544/docs/pass-08/native-resource-abi.md)

The read-only shell registry describes implemented capabilities and feature availability. Its commands perform an inherited-resource observation or offline evaluation in a separate adapter process. None admits an execution request, changes a limit, or calls the production CLI. A nested invocation receives the same inherited OS envelope and establishes no shared budget. [Shell control contract](shell-control.md)

The ASL session counts requests and enforces transport deadlines within one connection. Reset preserves that accounting, the inherited OS envelope and prior evidence. Session discovery grants no permission, and invoking a read-only tool reuses the same Rust validation as a one-shot invocation. [Session authority and lifecycle](session.md)

Deployment authorization, direct containment, workload preservation and mutation safety are separate concerns. [Workload preservation law](workload-preservation.md)
