# Execution admission

1. Freeze a validated operator policy and an `ExecutionRequest` with positive deadline and per-stream byte limits.
2. Read the supervisor's current soft and hard limits. Evaluate the policy and enforce the operator adjustment ceiling. Insufficient hard limit or missing adjustment authority fails before spawning the helper.
3. Spawn the trusted `asl-memlock-exec` binary. It independently reads its inherited limits and compares them to the plan. It raises only the soft limit when authorized and within the observed hard ceiling.
4. Re-read both limits in the helper. If the soft or hard limit mismatches, fail without executing the target. Send verified values over the private control socket.
5. Exec the target in the same process. The target gets null stdin and inherits the verified limits. Report exec errors on the control socket.
6. Reap the direct child and return its status and bounded stdout/stderr with the verification evidence. For trusted Shirudo CLI transcripts, `shirudo::observe_cli_startup` recognizes the pinned hardening diagnostics, with a specific memory-lock failure variant.

Preflight, subprocess transport, child observation, configuration, verification, helper protocol and target exec failures have separate typed paths. Completed nonzero or signaled status remains in the raw transcript. Startup classification recognizes diagnostic evidence; all other transcripts remain unconfirmed at that layer. Operation-specific decoding can independently qualify dispatch and results. A signal after the helper's ready record may occur in the brief interval before target exec, so the transcript alone carries no proof of how far the target progressed.

The caller owns target and helper provenance, command authorization, cwd and environment. An agent request does not supply the helper, executable authority or ceilings. The API currently supports trusted, non-forking commands with null stdin. No generic command authorization, namespace isolation, or verdict decoding is implied.
