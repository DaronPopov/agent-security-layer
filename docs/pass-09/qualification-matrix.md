# Qualification matrix

PASS 09 reused the independently built, verified pinned PASS 08 operator and builder. SHA-256, loader closure, fixture identities and observed environment are retained with the experiment. Reproduce the executables using the pinned build procedure. [PASS 08 CLI qualification](../pass-08/cli-qualification.md)

| Command and fixed workload | 8 MiB results | Startup or dispatch evidence |
|---|---:|---|
| Operator version | 10/10 exit 1 | Memory-lock failure before dispatch |
| Builder help | 10/10 exit 1 | Memory-lock failure before dispatch |
| Operator inspection, known 704-byte Java artifact | 10/10 exit 1 | Memory-lock failure before dispatch |
| Operator inspection, malformed 11-byte input | 10/10 exit 1 | Memory-lock failure before dispatch |

Every primary trial passed ASL admission with verified 8,388,608-byte soft and hard limits. All 40 had empty stdout and the same upstream memory-lock diagnostic on stderr. No timeout or overflow occurred in the production matrix. Budgets of 16, 24, 28, 29, 30, 32, 48, 64, 128 and 256 MiB were unavailable for every command. The runner generated no refinement trials because there was no transition to positive dispatch evidence. Malformed rejection remains unqualified.

On a larger authorized runner, each command has its own deterministic refinement. The runner takes a preceding uniformly memory-lock-failing coarse point and the first uniformly dispatch-confirmed point, samples page-aligned midpoints and stops on mixed outcomes. The raw sweep remains authoritative for nonmonotonic or mixed evidence. A reported bracket applies only to the tested executable, loader, command and fixture. The fixed known fixture is the only valid artifact size in this pass.

[Machine-readable profiles](resource-profiles.md)
