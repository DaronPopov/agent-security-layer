# Qualification runner

Run the Bash entry point as the unprivileged operator account. It loads and freezes policy, validates the two production binary digests, checks Linux cgroup v2 headroom, creates a private working directory, records the loader closure, and executes the allowlisted trials sequentially. It removes the private working directory on exit and keeps the bounded evidence directory requested by the operator. A new results directory is required for each run.

| Environment field | Default | Validated setting |
|---|---|---|
| RUNNER_BACKEND | inherited | inherited |
| RUNNER_MEMLOCK_HARD_MIB | 256 | Integer 8–1024 |
| RUNNER_MEMLOCK_SOFT_MIB | 8 | Integer 1 through configured hard ceiling |
| MEMLOCK_TEST_BUDGETS_MIB | 8 16 24 28 29 30 32 48 64 128 256 | Up to 24 increasing integers, starting at 8, at or below configured hard |
| TEST_REPETITIONS | 10 | Integer 1–20 |
| TEST_TIMEOUT_SECONDS | 5 | Integer 1–30, plus a separate outer guard |
| ALLOW_UNLIMITED | false | true allows an inherited unlimited hard value, clamped to the finite configured ceiling in the disposable trial |
| TEST_DIAGNOSTICS | true | true or false |

Policy values are MiB. Bash `ulimit -l` on this runner takes KiB. Rust and the kernel report bytes. Refined values are aligned to the kernel page size. The initial trial soft limit is the smaller of the configured soft and trial budget. The hard limit in each disposable trial is the smaller of the configured and inherited hard limits. The driver checks both effective values using ASL, then calls `admission::execute`. ASL verifies the helper's limits before target exec, applies any explicitly authorized soft increase, and caps output at 16 KiB per stream. The driver checks real, effective, saved and filesystem UIDs/GIDs and zero effective, permitted and ambient capabilities. `setpriv --no-new-privs` runs before the driver, helper and target.

The outer GNU timeout owns a process group, including the helper and target. On SIGINT or SIGTERM the runner signals the group and waits for its wrapper. ASL owns direct-child reaping during ordinary timeout and overflow. On operator interruption, remaining terminated children can be reaped by the processes that adopt them. The contract is a trusted foreground runner with non-forking native targets, a trusted shell environment and a trusted loader directory.

| Exit | Meaning |
|---|---|
| 0 | All requested budgets were exercised. Read per-trial results for command outcomes. |
| 20 / 21 | Invalid policy / unsupported backend. |
| 22 | Provisioning or privilege authority denied at runner entry. |
| 23 | Missing, invalid or unverified input or loader closure. |
| 24 | Resource observation, memory headroom, alignment or parent verification failure. |
| 25 | Trial infrastructure failure. See the final trial record. |
| 26 | Higher budget unavailable under the actual hard limit. Feasible results retained. |
| 130 / 143 | Operator interruption. Partial results retained. |

[Provisioning authority](provisioning-authority.md) · [Result format](resource-profiles.md)
