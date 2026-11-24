# Attachment metadata ABI

The sole adapter entry point is `asl_shirudo_attachment_v1`. It is an internal static-link contract, versioned by symbol. The C header declares `uint8_t`, `size_t`, `uint32_t`, and `int32_t`; Rust declares equivalent `u8`, `usize`, `u32`, and `i32` on the supported x86-64 GNU/Linux target. The C implementation includes the prototype before the upstream header's fixed-width-name poison pragmas. The compiler checks its compatible Linux typedef definition. The ABI crosses no aggregate, enum, bitfield or pointer-to-pointer layout.

| Input or output | Contract |
|---|---|
| Bytes and length | Readable byte slice, immutable for the call. Empty Rust slices are accepted at the ABI level and produce a metadata rejection. The parser reads fields using endian helpers and copies records. ASL caps data at 1 MiB. |
| Counts | Caller-supplied enclosing expectations, with 64 maps and 256 programs at most. The parser compares the counts to the bytes. This comparison confers no provenance. |
| Output | One aligned and writable distinct `uint32_t` cell. Written only on success and contains the aggregate XDP device-class mask. Zero means no declared XDP classes. Bit 16 means the declared unknown device class and differs from an unknown API capability. |
| Status | 0 success, 1 invalid metadata, 2 unsupported metadata version, 3 size/count limit or overflow, 4 native allocation failed, 5 invalid ABI pointer argument. Any unexpected upstream status is preserved and Rust reports an unexpected status. An unexpected bit in a successful response yields an error. |

The cap includes the complete metadata block. The inferred allocator bound depends on both the record count and variable data sizes, including names and offsets. It is a bounded input policy rather than a universal process memory ceiling. The only expected system failure on this path is allocation failure. This pass did not fault-inject allocator failure.

The C adapter keeps one temporary `prog_spec` array and nested native allocations. It aggregates and calls `prog_specs_free` before returning. Upstream initializes target FDs to -1 and frees every partially built spec on rejection. Rust owns the input and scalar result throughout. No borrowed interior pointer leaves C. Multiple owned Rust summaries are independent of each other and of the original input. No native handle needs `Send` or `Sync` assertions. (`util/upatch.c:662–690,707–850,853–1014`.)

Public surface under `native-shirudo` is `shirudo::inspect_attachment_metadata`, `AttachmentCounts`, `AttachmentSummary::xdp_class_mask` and `AttachmentError`. The summary describes parsed declarations. Signature, container consistency, attach-target existence and policy correctness are outside this operation.
