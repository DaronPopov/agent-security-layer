# Resource evaluation

Let B be the requested allowance, S the observed soft limit and H the observed hard limit.

| Condition | Decision |
|---|---|
| Observation absent | `ObservationUnavailable` |
| B ≤ S | `AlreadySatisfied` |
| S < B ≤ H | `AdjustmentPermitted` |
| H < B | `HardLimitInsufficient` |

Unlimited sorts after every finite value. A finite soft limit and unlimited hard limit permit a soft increase to unlimited only with an explicit unlimited adjustment ceiling. Unlimited soft with finite hard is inconsistent. Zero soft and hard are representable observations.

`AdjustmentPermitted` describes the ceiling calculation. A separate check enforces operator authorization. OS configuration and verification occur later and each can fail. An already-satisfied allowance keeps the inherited soft limit, even when that limit exceeds the requested minimum or the adjustment ceiling. An actual observation error carries its OS error. An absent observation in pure evaluation carries no OS error.

Concurrent independent evaluations share immutable values and make no syscalls or allocations. Admission establishes an allowance comparison and an authorized plan. Startup and command behavior require their own evidence.
