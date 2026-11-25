# Locked-memory resource domain

| Value | Meaning |
|---|---|
| `ResourceLimit` | Finite bytes, including zero for observations, or explicit `Unlimited`. |
| `ResourceBudget` | Validated positive finite byte count or explicit unlimited request. |
| `ResourceObservation` | Validated soft and hard pair with soft at most hard. |
| `ResourcePolicy` | Operator-selected budget and optional authorization ceiling for raising a child's soft limit. |
| `ResourceDecision` | Pure comparison of requested bytes to an observation. |
| `Admission` | Observed pair and an authorized soft-limit increase, if needed. |
| `AdmittedExecution` | Admission, verified child limits and a raw process transcript. |

The four central constants describe the shipped policy: `MEMLOCK_REQUIRED = true`, `MEMLOCK_BUDGET_BYTES = None`, `MEMLOCK_AUTO_CONFIGURE = false` and `MEMLOCK_FAILURE_POLICY = Reject`. The observed failure provides a lower bound for the tested binaries. It provides no basis for a production default. `ResourcePolicy::from_operator` rejects missing budget. The constructor accepts validated budgets and explicit adjustment authority; callers must source both from operator configuration. The policy is immutable once built, and `ExecutionRequest` carries no authorization.

The native infinity encoding reserves `u64::MAX`. A finite value of `u64::MAX - 1` is representable. Observation and budget constructors reject a finite sentinel and the budget constructor rejects zero. Linux accounts lockable memory in whole pages, so byte-level admission compares raw allowance while the kernel applies page rounding.
