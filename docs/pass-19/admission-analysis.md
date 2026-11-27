# Production-aware admission

The existing arithmetic covers slot count, worker memory and visible charged headroom. It is a preflight for the ASL execution budget. A spare CPU sample or a small current memory charge conveys no lasting capacity. ASL cannot infer a production reservation from utilization, cpuset visibility or the absence of pressure at a sampling point.

| Proposed input | Meaning and ownership |
| --- | --- |
| CPU availability and placement | Record effective quota and cpuset readbacks. A real reservation or isolated placement must be enforced by an external operator under a separate qualified policy. |
| Aggregate memory and locked bytes | Keep finite ceilings and account for locking as part of aggregate memory. Check ancestor headroom and transient charges. A charge sample does not reserve any bytes. |
| Concurrent ASL slots | Budget against configured maximum using existing arithmetic. Lower slots or tighter externally supplied caps can be assessed using fixed protected workloads. |
| Reserved production capacity | Treat the operator's protected capacity policy as an immutable requirement for the request. Verify effective enforcement independently. |
| Maintenance budgets and windows | A future trusted operator contract can bind an independently authorized, bounded window and budget to an invocation. Admission must stop on expiry or loss of required evidence. |

No new ASL primitive was warranted by the blocked delegated runtime and synthetic measurements. A future pure admission predicate can consume measured observations and requirements separately, with explicit unavailable and stale outcomes. It should neither change production scheduling nor acquire new execution or mutation authority.
