# Shell control contract

The fixed registry backs help, capability discovery and dispatch. Commands take literal argv as shown below. Artifact input alone comes from stdin. The shell never opens a caller-specified path for a tool. Redirect an approved artifact yourself using a descriptor you control.

| Command | Input |
|---|---|
| `help` | No arguments. No command also shows help. |
| `capabilities` | No arguments. Lists the registered native tools and their availability. |
| `session` | No arguments. Starts a bounded ASL stdio session. |
| `authority observe` | No arguments. Reads inherited memlock soft and hard limits. |
| `artifact inspect` | No arguments. Exactly one raw artifact on stdin, delimited by EOF, at most 1 MiB. |
| `condition evaluate` | `PREFIX [RELEASE]`. Each operand is at most 255 bytes. Omitting RELEASE supplies a missing fact. An empty argument supplies an empty fact. |
| `selector compare` | `[LEFT_FIELDS] -- [RIGHT_FIELDS]`. Repeat `--arch VALUE`, `--build-id VALUE`, `--release-prefix VALUE`, `--kconfig KEY VALUE` or `--label KEY VALUE`. Repeated keyed entries collect alternatives in the same selector. |
| `digest normalize` | `OCI_SHA256_DIGEST`. Exactly 71 bytes, with the literal `sha256:` prefix and 64 hex digits in either case. |
| `guard compare-name` | `NAME EXPECTED_NAME`. Literal names of at most 15 and 255 bytes respectively. |
| `qualify-memlock` | The existing six operator arguments. This entry is excluded from agent discovery. |

Selector values are UTF-8, up to 255 bytes each, with bytes below 0x20 rejected by the library. Omitting a field leaves it unconstrained. An option without an operand is an invalid frame. An explicit empty string is one supplied alternative, subject to normal selector validation and evaluation. The transport has a 1,024-operand and 64 KiB argv cap. Unix argv cannot carry NUL bytes. Supply literal newlines and other representable bytes as a quoted argument. Raw artifact bytes preserve all byte values. Use an already-open regular file or a pipe from a bounded producer. The OS applies its argv limit before the adapter can enforce its narrower limit. Device streams and endless sources are outside the supported input contract. The timeout bounds reading from a stalled inherited pipe. Shell redirects can block before ASL starts.

Agent-facing success emits one JSON line with `schema` 1. Observations contain `resource=memlock`, `soft_bytes`, and `hard_bytes`; an unlimited limit is the string `unlimited`. Artifact records contain `artifact_version`, `backend`, `directive`, `declared_maps`, `declared_programs`, and nullable `xdp_class_mask`. Condition records contain `outcome` equal to `matched`, `not_matched` or `missing_release`. Selector records contain `relationship` equal to `proven_disjoint` or `not_proven_disjoint`. Guard-name records contain `outcome` equal to `matched` or `not_matched`. Digest records contain `digest`, the canonical lowercase reference supplied by the caller. Each record identifies the operation in `command`. Discovery reports each command's implementation, required Cargo feature and availability. Availability never conveys authorization.

Invalid command or argv returns 64. Invalid artifact, selector, digest or guard-name data returns 65. Missing feature or backend returns 69. Backend and unexpected evaluator failures return 70. Stdin or stdout I/O failure returns 74. Digest output allocation failure returns 75. GNU timeout returns 124 for expiry and may return 137 after forced termination. The observed GNU supervisor also returned 124 after forwarding an external TERM, so that status alone does not establish the cause. Missing adapter availability is established before operand validation. Failures use stderr and an exit status; native semantic negative or missing outcomes are successful records with exit 0. This surface exercises no authority-changing operation and issues no authority grants. Producer/consumer interruption can still break an output write.

The shell uses a trusted installation, fixed adapter release path, system Bash and GNU timeout. Each adapter invocation has a five-second deadline and one-second kill grace. Rust constructs output of at most 512 bytes from fixed tokens and checked scalars. Discovery builds one line from the fixed shell registry. The shell streams that output with no capture. The deadline applies to the command process. This surface imposes no aggregate session, descendant, CPU or kernel-uninterruptible-task limit. Native parsing shares a crash domain with its disposable command process.

Noninteractive Bash may evaluate BASH_ENV before entrypoint code runs. Start under an operator-controlled Bash environment with BASH_ENV unset or trusted. Loader hooks can also run before sanitization. The entrypoint normalizes PATH and locale and removes common loader injection variables from descendants. Binary, dynamic loader and system command provenance remain operator trust inputs. The shell is no sandbox.

Initialization is local validation and fixed invocation setup. A tool hands process ownership to timeout via exec. Qualification retains ownership of its own process group and private workspace and handles interruption. The separate stdio binding owns an invocation context and explicitly supports reset and shutdown within that context. Nested invocations inherit OS limits and cannot replenish or increase authority. [Session contract](session.md)
