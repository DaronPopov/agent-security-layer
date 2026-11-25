# Guard-name comparison

`guard::compare_guard_name(name: &[u8], expected: &[u8]) -> Result<GuardNameMatch, GuardNameError>` is available with `native-shirudo`. It accepts a literal name of 0–15 bytes and a literal expected name of 0–255 bytes. Embedded NUL is invalid. Comparison is bytewise and case-sensitive. Shirudo compares the literal name with the expected name limited to the first 15 bytes. It returns matched for two empty operands and requires exact equality for names shorter than 15 bytes. Long expected names that share the same first 15 bytes can produce the same match. A 16-byte literal name is rejected before native entry. This API compares text, and trusts the caller for its provenance.

## ABI decision and closure

`asl_shirudo_guard_name_v1` is one hidden, synchronous C bridge. Its two readable byte spans have explicit lengths. Rust guarantees the borrows and pointer lifetimes for the call, and C checks bounds before reads. Empty spans bypass all reads and copies. C uses initialized stack arrays of 16 and 256 bytes, copies admitted spans without arithmetic or casts that narrow lengths, and supplies terminated strings to the pinned predicate. The predicate reads at most 16 and 15 bytes respectively. The one item-local unsafe call returns an integer translated exhaustively into an owned enum or explicit error. No pointer or borrowed output returns. C writes no external buffer, allocates no heap memory, and has no cleanup or resource-failure path. The native code shares the worker's failure domain.

The build adds the small bridge and upstream `util/identity.c` with the pinned vendored libbpf headers for that translation unit. Other functions in the upstream object are compiled into separate sections. Link garbage collection retains `guard_name_matches` and discards its environmental siblings. The worker links no libbpf, retains no BPF API references or identity reader, and uses only the libc string operations of the leaf. `BPF_OBJ_NAME_LEN == 16` is asserted at build time. No upstream file is modified.

## One-shot and session

```bash
shell/asl.sh guard compare-name shirudo_bpffs_s shirudo_bpffs_sb
```

```json
{"schema":1,"command":"guard compare-name","outcome":"matched"}
```

Session compatibility uses the existing literal string array.

```json
{"schema":1,"id":"g1","op":"invoke","tool":"guard compare-name","args":["shirudo_bpffs_s","shirudo_bpffs_sb"]}
```

A mismatch changes the outcome to `not_matched` with exit 0. Wrong arity returns 64. Invalid lengths return 65. Session framing rejects NUL before argv construction. Unavailable native capability returns 69. An unknown C status returns 70. One-shot failure emits no JSON record. The shared worker result size, deadline and session framing rules apply.

This one-shot pipeline emits separate name and artifact observations and clears all worker state on completion.

```bash
set -o pipefail
shell/asl.sh guard compare-name shirudo_bpffs_s shirudo_bpffs_sb |
  jq -e 'select(.schema == 1 and .outcome == "matched")' |
  jq --slurpfile artifact <(
    shell/asl.sh artifact inspect < docs/pass-03/qualification/structural-java.upatch
  ) -e 'select(($artifact | length) == 1 and $artifact[0].command == "artifact inspect") |
        {name_outcome: .outcome, artifact: $artifact[0]}'
```

Neither observation establishes BPF identity, artifact provenance or authorization. The name example is a supplied literal, independent of the supplied Java fixture.
