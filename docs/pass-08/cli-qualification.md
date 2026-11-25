# Production CLI qualification

The operator and builder were rebuilt with the pinned upstream production Makefiles in a disposable clone. The staged Ubuntu dependency versions match PASS 03, and the downloaded kernel package and BTF matched the published checksum and PASS 03 BTF hash, respectively. Qualification used UID 1000, C locale, a private HOME/cwd and the staged loader directory. ASL set a two-second deadline, 16 KiB per output stream and a 256-byte control cap. [Build procedure](../pass-03/native-build.md)

| Executable | Bytes | SHA-256 |
|---|---:|---|
| shirudo | 7,020,584 | 9693fca205b06b76f309cc544fca515e3a541f6f00e6cda2bb2d0bf7e6e06f19 |
| shirudo-build | 5,093,720 | 622c5c7b006f671bdb8af20fdbec6111be729d564308bebdeee11435fe3df3fb |
| asl-memlock-exec | 487,256 | 6c96ae0206332360b586711e471ff46e6d5c1f2c0f418f7f4ba84b65f7e1f687 |

Known input was `docs/pass-03/qualification/structural-java.upatch` (704 bytes, SHA-256 `8a32dd593810a6bf859890d2a3a6c0066c5a9d301faa754eba53424bb4eee532`). Malformed input was the 11 bytes `bad upatch\n` (SHA-256 `43316063f184435008347e7dd31bc277647edcac83a8715de6755b1ece44fe65`).

| Inherited soft / hard | Case | ASL preflight and verification | Native result |
|---|---|---|---|
| 8 MiB / 8 MiB | `version`, `upatch info --json` on known input, same on malformed input | Declared 8 MiB satisfied, verified 8 / 8 | Each exited 1 at memory locking |
| 4 MiB / 8 MiB | Same three commands, adjustment authorized | Declared 8 MiB adjustment permitted, verified 8 / 8 | Each exited 1 at memory locking |
| 8 MiB / 8 MiB | Builder `--help` | Declared 8 MiB satisfied, verified 8 / 8 | Exited 1 at memory locking |
| 4 MiB / 8 MiB | `version`, adjustment withheld | `AdjustmentUnauthorized` | Target unlaunched |
| 8 MiB / 8 MiB | `version`, declared 8,388,609 bytes | `HardLimitInsufficient` | Target unlaunched |
| 8 MiB / 8 MiB | `version`, declared unlimited | `HardLimitInsufficient` | Target unlaunched |
| Startup-sufficient soft/hard | Version and inspection matrix | Runner cannot provide it | Unqualified |
| Unlimited hard | Unlimited or finite budget | Runner cannot provide it | Unqualified |

Every native exit in the table had empty stdout and the exact stderr line `hardening: cannot lock process memory: Cannot allocate memory` followed by LF. Separate direct strace captures observed successful exec, personality reset, CPU/file-size limit resets and the final `mlockall(MCL_CURRENT|MCL_FUTURE) = -1 ENOMEM`, followed by exit 1 for both operator and builder. The command handlers never ran. Attempts in disposable prlimit processes to raise the hard allowance by one byte and to make it unlimited each returned exit 1, empty stdout, and `prlimit: failed to set the MEMLOCK resource limit: Operation not permitted` followed by LF.

The lower-soft scenario establishes that the hard ceiling was sufficient for the declared 8 MiB experiment and that the increase survived exec. A future qualification runner needs an operator-provisioned ceiling that allows threshold measurement for the exact executable and loader closure, followed by separate measurement of version, known/malformed artifacts and workload growth. [Memory-lock analysis](memory-lock-analysis.md)
