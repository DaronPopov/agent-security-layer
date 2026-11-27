# Future mutation safety contract

PASS 19 makes no live mutation capability or guarantee. A separate pass requires pinned upstream contract evidence, operator authorization, application cooperation, a disposable target and independent correctness and continuity criteria.

| Boundary | Required evidence and owner |
| --- | --- |
| Execution admission | ASL verifies the external execution budget and applicable limits. This grants authority only for bounded execution. |
| Target identification | Independently resolve a stable kernel or application target identity and verify it at each authorized transition. ASL must distinguish identity from ownership, permission and applicability. |
| Mutation authorization | The operator issues an explicit, auditable grant for the target, artifact, allowed operation and validity window. Activation and reversal permissions are separate. |
| Patch applicability | Shirudo's applicable guarantees must be tied to the exact pinned upstream behavior. Verify artifact and target compatibility. ASL tracks provenance and validates the contract for the requested operation. |
| Active execution consistency and synchronization | Application and runtime owners must define safe execution points, concurrent semantics, and the meaning of quiescence. Native enforcement properties require separate authoritative evidence. |
| State preservation | Application-specific correctness oracles must exercise active requests, in-flight state, persistence, recovery and process identity. |
| Verification | An independent observer verifies effective target state, output invariants and request continuity. A successful patch tool exit indicates only its documented outcome. |
| Rollback feasibility | The operator and application owner establish tested state compatibility and safe reversal prerequisites. Irreversible changes require a separately approved recovery plan. |
| Post-mutation continuity | Verify correctness, workload resource limits, availability and recovery for the full authorized observation window before promotion. |

Document stop conditions, ambiguity handling, exact ownership, approved environments and residual risks before any future mutation qualification. Require separate negative controls for stale identity, revoked authorization, lost synchronization, rollback failure and interrupted verification. Resource isolation evidence can inform execution admission and coexistence. Mutation consistency remains its own proof obligation.
