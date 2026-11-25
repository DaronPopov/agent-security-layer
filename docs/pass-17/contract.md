# Invocation ownership and admission

Baseline `b72b6557578d5d2dfc2d2411493818a80bdf0045`. Before changing behavior, this pass selected three compatibility changes. Delegated batches must fit observed budget and zero parent swap. Unresolved ownership is a distinct batch failure (76) and stops further admission. An invocation deadline stops admission and suppresses buffered stdout. Successful schema-1 records, one-shot workers, session ABI and existing partial-result ordering remain compatible.

The operator provides an exclusive delegated parent and a direct `supervisor` leaf. Worker IDs derive from a kernel-generated invocation UUID and job index, rather than PID or the output of a resource-creating subprocess. The planned identity is available before acquisition. Invocation and worker identities do not grant authority.

## Ownership states

| State | Owner and transition |
| --- | --- |
| Planned | Rust reads one kernel UUID per invocation and appends the one-based job index. The name is passed as a literal argument. The operator owns the exclusive parent and runtime. |
| Acquiring | Bash installs cleanup and signal traps before creating the exact leaf or Docker name. Cgroup workers reject a pre-existing leaf. A TERM between successful mkdir and assignment is handled using the precomputed path. Docker uses both the planned name and an identical `org.asl.worker` label. |
| Owned | Bash applies and verifies cgroup controls. Docker retains the ID returned by create. The Docker remover verifies the label, name and immutable ID before removal. Neither mechanism treats a stale PID as resource identity. |
| Executing | Bash launches the existing one-shot adapter. Cgroup workers migrate before native exec and apply Landlock plus no-new-privileges. The existing 5 s native deadline and 1 s kill grace apply. Docker attach retains its 8 s + 1 s allowance to include start/attach overhead. |
| Cleaning | Bash ignores repeat TERM/INT while releasing already-owned resources. Cgroup cleanup first tries rmdir and uses `cgroup.kill` followed by at most 20 removal attempts if populated. Docker checks the exact label before remove and confirms name absence on the same daemon. Rust owns the direct wrapper and both pipe readers and waits for wrapper completion. |
| Released or unresolved | Success requires wrapper completion and successful cleanup. If identity, creation outcome, removal or direct reap cannot be confirmed, the supervisor reports 76 with the planned identity when available, stops admission and drains existing slots. Both wrappers retain primary status in cleanup-failure diagnostics. |

The Docker create request can race its client timeout. Even if the exact name appears absent during cleanup, a timed-out or interrupted create remains unresolved. A daemon may accept it late. The exact name and label are the operator's recovery identity. A cgroup collision is also unresolved and leaves the pre-existing leaf alone. Docker jobs use a separate per-invocation container per slot and do not share the delegated-parent arithmetic.

## Deadlines and status

Tokio uses a monotonic 180-second invocation admission window. Once observed, expiry stops new admissions, drains active wrappers and suppresses stdout with exit 124. The direct wrapper deadline is 10 seconds inside the image and 36 seconds for the Docker wrapper. On expiration, Rust first requests TERM from the owner, allows three seconds for it to exit, then requests SIGKILL and allows two seconds for reap. Signal command wait and escalation use separate one-second waits. A hard kill or unresolved wait never counts as successful cleanup. Bash's Docker setup, inspection, attach and removal calls use their own bounded timeouts. This is escalation policy. It provides no strict wall-clock guarantee for kernel-blocked calls or a stalled daemon. A stuck direct child can survive escalation.

Both streams retain at most 4 KiB per worker. Readers drain concurrently and are joined or aborted and joined after a two-second post-reap deadline. A jq validation child has two seconds before kill and reap. Exit 0 means all jobs succeeded. Exit 1 means an ordinary item failed, with successful records still published in submission order. Exit 64 covers invalid batch arguments. Exit 69 covers unavailable delegation or rejected aggregate admission. Exit 74 covers supervisor I/O. Exit 76 covers unresolved ownership. SIGINT/SIGTERM consumed during coordination take precedence, returning 130/143 and suppressing stdout after drain. Already-ready signals take priority over admissions and the transition to publication. Final writes occur after workers are gone. Publication can block, and signals arriving after the final poll do not retroactively undo bytes already sent. A broken stdout pipe yields 74.

## Aggregate admission and authority

Delegated mode uses the finite parent, requires zero parent swap and checks the supervisor PID in the direct `supervisor` child. Rust reads the parent's and visible ancestors' `memory.max` and `memory.current` and uses the least observed unsigned free budget. A missing ancestor controller file ends the visible hierarchy walk. The condition is checked with overflow-safe arithmetic before dispatch:

```text
configured slots × (worker ceiling + 4 MiB) + 32 MiB ≤ observed free budget
```

This uses the configured maximum even for smaller inputs. The worker limit remains 32–512 MiB, at most eight slots, and no more than 64 jobs. Charge samples can change immediately. Headroom is an admission margin and it neither reserves memory nor rules out ancestor OOM. A tighter hidden ancestor may still constrain the invocation. The operator owns exclusive scheduling of parents and any broader aggregate constraint. The worker only reports local OOM if the local counters and SIGKILL agree. CPU/PID limits come from the runtime. No per-leaf CPU/PID support was added.

## Recovery

Use a stopped or demonstrably quiesced invocation and its exact planned identity in a dedicated operator-owned subtree. When the supervisor is killed without diagnostics, use the exclusive service/container scope identity recorded by the operator. A bare directory name, PID or prefix match is insufficient. Confirm the canonical parent, exact child and owner. Confirm the resource was created by that invocation before acting. For a cgroup still populated, write `cgroup.kill` on that exact leaf, verify `populated 0`, and only then remove it. An already absent verified leaf is a no-op. For Docker, inspect the exact name on the same daemon and require the matching ownership label and known immutable ID where available. A timed-out create requires operator confirmation that daemon work has quiesced before treating absence as final. Refuse ambiguous identity. There is no automatic sweep or background reconciliation.
