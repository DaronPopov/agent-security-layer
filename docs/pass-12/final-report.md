# PASS 12 session report

PASS 12 started from `6a49385b3c8cbc9e5c15b8a086086539f23bf13a` on main and origin/main. The pinned independent Shirudo checkout at `3dced1795c8772836f65e3efbcabd1f52f3de022` remained pristine. PASS 01–11 history and evidence, public Rust library imports, native feature gates, executable names, and the five hidden ABI symbols are preserved.

`shell/asl.sh session` adds a serial ASL stdio binding over the existing registry. Capabilities, invoke, reset, and shutdown use schema-1 JSON Lines. Bash owns lifecycle and dispatch, jq normalizes bounded request data, and private Rust binding modes enforce byte framing and bounded capture. The existing one-shot Rust adapter still validates all tool operands. The session has no workspace, persistent Rust state or concurrent tool queue. Reset verifies the clean request boundary while preserving counters, deadline and inherited authority. Shutdown acknowledges once and stops reading. No MCP or JSON-RPC is implemented. [Exact grammar, lifecycle and bounds](../architecture/session.md)

The inherited envelope remains authoritative. Nested Bash produced the same resource observations and preserved the parent limits. The separate existing qualification route ran four baseline-only production trials. All four verified admission at 8 MiB and failed Shirudo memory locking before dispatch. No larger budget was attempted. Production startup, dispatch and workload memory remain unqualified.

## Validation

Default Cargo passed 20 tests and native Cargo passed 55, with one compile-fail doctest per lane. Formatting, warnings-denied Clippy, locked checks and builds, dependency inventory and source cap passed. Five sanitizer ABI harnesses and 67 pinned upstream unit/fixture cases passed. Bash syntax, ShellCheck, the existing one-shot shell checks in both feature lanes, and all 19 qualification runner checks passed. The new session regression passed in both lanes. No requested local gate was skipped.

The native session compared all four tool results to direct one-shot results. The default session verified unavailable results. Tests exercised correlation, strict shapes, last-key normalization, non-ASCII/injection byte boundaries, malformed JSON, missing and extra fields, unknown operations/tools, CRLF, NUL, invalid UTF-8, partial EOF, the exact and oversized frame limits, slow input, blocked output, broken pipe, request exhaustion, reset preserving count and overall deadline, shutdown, timeout, SIGINT, SIGTERM, synthetic child failure and oversized capture. The synthetic sleeping adapter was absent or terminated after interruption. The worker creates no filesystem state to reclaim. The worker descriptor count remained stable across repeated resets on one connection, and its process was gone after shutdown.

## Size and ownership

| Metric | PASS 11 | PASS 12 |
|---|---:|---:|
| Tracked / authored files | 162 / 141 | 168 / 147 |
| Handwritten sources / lines | 57 / 4,964 | 61 / 5,487 |
| Rust lines | 3,306 | 3,406 |
| Bash lines | 778 | 1,172 |
| jq filter lines | 0 | 27 |
| C and headers / CI lines | 825 / 55 | 825 / 57 |
| Root / immediate src entries | 16 / 7 | 16 / 7 |
| Largest handwritten file | 188 | 194 |
| Third-party Rust dependencies | 0 | 0 |

The binding required an exact-byte Rust reader to avoid Bash NUL handling and buffered read-ahead, a jq filter for envelope semantics, and one Bash worker for synchronous lifecycle and error handling. The new regression script exercises OS process behavior and is the largest part of the test additions. The source cap now counts jq filters. The default/native optimized adapter grew from 446,208/496,208 to 458,992/502,968 bytes. Default/native rlibs remain 99,410/335,854 bytes. The C archive is unchanged at 62,626 bytes, the helper at 487,272 and the qualification driver at 563,096.

## Performance

The table reports milliseconds as median (min–max). A Bash harness measured 40 direct and one-shot trials after five discarded warmups. Five sessions contributed eight warm round trips each, excluding the first response. Requests were 42/73/88 bytes including LF. Startup includes the first response. Shutdown covers a shutdown frame through response and process exit.

| Operation | Direct adapter | One-shot Bash | Warm session |
|---|---:|---:|---:|
| Capabilities | 0.527 (0.493–0.633), feature probe only | 4.873 (4.637–5.344) | 12.584 (12.107–13.185) |
| Authority observe | 0.532 (0.509–0.598) | 4.406 (4.240–4.742) | 13.398 (13.023–13.780) |
| Condition evaluate | 0.528 (0.497–0.876) | 4.461 (4.277–4.901) | 13.450 (13.051–13.970) |

Across the five observations for each operation, startup medians were 21.389–22.160 ms (overall 21.117–22.371). Shutdown medians were 7.745–8.084 ms (overall 7.479–8.133). Separate GNU time samples reported 2,300–2,340 KiB max RSS for direct adapter invocations, 8,168–8,384 KiB for one-shot Bash, and 8,260–8,364 KiB for sessions. Separate strace samples counted 1 exec in each direct trial, 4 through one-shot Bash, and 21–22 for session startup plus one request and shutdown. A warm capability/invocation takes 9/10 exec stages, including framing, jq, timeout and the one-shot adapter.

PASS 11 used a different launch harness and measured 0.40–0.42 ms direct and 4.26–4.71 ms through Bash for its selected tools. These results show additional session framing overhead. The warm session keeps the shell context alive and continues to launch a new adapter for each invocation. It establishes no speedup or persistent native evaluator.
