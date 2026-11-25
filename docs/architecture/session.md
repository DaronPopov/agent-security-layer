# ASL stdio session

Run `shell/asl.sh session` from the trusted installation with a matching release adapter, GNU Bash/coreutils and jq 1.7 or later. The default-feature adapter supports the session and reports native tools unavailable. The native-feature adapter enables the same tools as the one-shot registry. Qualification is operator-only and absent from discovery and session invocation.

Each request is one UTF-8 JSON object followed by LF. CRLF is accepted. Schema is JSON numeric 1. The ID is a 1–64 character ASCII string from `[A-Za-z0-9._-]`, supplied by the caller and echoed. Repeated IDs are permitted for a serial connection. Each line must contain exactly one value. Unknown fields in a recognized operation are rejected. jq is the single parser and normalizer: duplicate object keys, including nested keys, use the last occurrence. All later stages use that normalized value, never the original line. The parser follows jq's numeric and Unicode semantics. Clients should emit unique keys for interoperability.

| Operation | Exact fields and values |
|---|---|
| capabilities | `schema`, `id`, `op="capabilities"`. Returns the one-shot discovery object. |
| invoke | `schema`, `id`, `op="invoke"`, `tool`, `args`. Tool is the exact space-separated registry identifier. |
| reset | `schema`, `id`, `op="reset"`. Verifies the clean boundary and reports state and counters. |
| shutdown | `schema`, `id`, `op="shutdown"`. Acknowledges closure and stops reading. |

For `authority observe`, `condition evaluate`, `selector compare`, `digest normalize` and `guard compare-name`, `args` is the existing argv operand array of strings, without the command tokens. Examples are `[]`, `["6.8","6.8.12"]` and `["--arch","x86_64","--","--arch","aarch64"]`. Digest normalization takes an array with one 71-byte OCI SHA-256 reference. Guard comparison takes two strings in the same order as the one-shot command. NUL in an argv string is rejected. Quotes, newline and empty operands are preserved as data. The existing Rust adapter still validates arity and content. For `artifact inspect`, supply `{"base64":"..."}` using standard padded base64 without whitespace. The request never names a path. Decoding passes bytes to the adapter's stdin. The 64 KiB frame cap allows fewer than 49,152 decoded artifact bytes after envelope overhead. The one-shot 1 MiB artifact input allowance remains available separately.

For example, on the 8 MiB runner:

```json
{"schema":1,"id":"r1","op":"invoke","tool":"authority observe","args":[]}
{"schema":1,"id":"r1","ok":true,"result":{"schema":1,"command":"authority observe","resource":"memlock","soft_bytes":8388608,"hard_bytes":8388608}}
```

Failures use `{"schema":1,"id":"r1","ok":false,"error":{"code":"unavailable"}}`. The ID is null only when unavailable, including fatal framing errors before a request can be decoded. Recoverable errors include `malformed_json`, `invalid_request`, `unknown_operation`, `unknown_tool`, `invalid_arguments`, `invalid_data`, `unavailable`, `tool_timeout`, `invalid_tool_output`, `io_failure`, `resource_exhausted` and `backend_failure`. Successful evaluation can report a negative or missing result. No result grants authority.

## Framing and deadlines

| Bound | Default |
|---|---:|
| Request bytes before LF, including optional CR | 65,536 |
| Captured tool stdout | 2,048 bytes |
| Serialized response, including LF | 4,096 bytes |
| Consumed request frames, including recoverable errors | 256 |
| Whole session, including processing and writes | 300 s |
| Time to receive each complete frame | 30 s |
| Per tool or capability probe | 5 s |

Operator-only environment overrides `ASL_SESSION_SECONDS`, `ASL_SESSION_IDLE_SECONDS` and `ASL_SESSION_REQUESTS` take positive decimal integers up to the defaults. Requests cannot set them. The outer monotonic GNU timeout owns the session process group. Inner foreground timeouts cover the frame reader and tool process without creating a separate group. Each deadline has one second of kill grace. These are process supervision bounds, subject to OS scheduling and uninterruptible tasks. They are not aggregate CPU, memory or descendant limits.

Bash cannot preserve NULs in variables and a buffered subprocess reader might consume later requests. The private adapter binding duplicates stdin, reads at most one byte at a time until frame termination or cap, and rejects NUL and invalid UTF-8 before publishing. It never reads ahead into another frame. A second binding caps capture before publishing tool output. Tool stderr is discarded in session mode. JSON decoding and response serialization use jq on bounded data. Stdout carries only response records. Broken consumers can lose the last record or observe a partial write. Overall deadline bounds blocked writes.

EOF at a clean boundary closes silently with exit 0. Partial EOF, invalid byte encoding and oversize frames are terminal, emit a null-ID error when possible, and exit 65 without draining. An idle timeout attempts a null-ID error and exits 124. Empty or malformed JSON lines consume one request and may recover. After the last permitted response the session exits 75 unless shutdown already requested closure. Initialization can fail with 64 for invalid overrides or 69 for missing/incompatible prerequisites. I/O failure is terminal and may surface as 74 or a broken-pipe signal. Hard timeout and forwarded signals may end the stream without a final response.

## Owned lifecycle

The worker starts CREATED, verifies binding prerequisites and becomes READY. Work is serial. Its frame, normalized request, argv and capture are request-local. Reset is a real clean-boundary check after preceding children have completed and scratch has left scope. It preserves the connection, diagnostic stream, inherited authority, elapsed deadline and request count. There is no persistent scratch or session workspace. Shutdown transitions to SHUTTING_DOWN, attempts one acknowledgment, and closes. EOF, exhaustion and recoverable process termination release the ephemeral descriptors and completed child stages. The timeout supervises the group on interruption. SIGKILL cannot run a cleanup handler.

The trusted Bash, jq, adapter and installation are operator prerequisites. The session cannot change inherited limits, run arbitrary executables or grant privileges. Nested independent sessions inherit the same OS envelope and have independent counters. A future protocol translator could map its discovery/invocation schemas onto these operations while preserving ASL results and errors. This binding implements neither MCP nor JSON-RPC.
