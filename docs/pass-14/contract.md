# OCI SHA-256 digest normalization

`agent_security_layer::digest::normalize_sha256_digest(&[u8]) -> Result<String, DigestError>` is available with `native-shirudo`. It accepts exactly 71 bytes. The prefix is `sha256:`, and the 64 hexadecimal digits accept either case. An invalid length, embedded NUL, alternate algorithm, invalid digit or incorrect prefix is malformed. Every successful value is 71 ASCII bytes with a lowercase hexadecimal payload.

## Native boundary decision

One private, hidden symbol, `asl_shirudo_normalize_digest_v1`, composes pinned `sha256_digest_decode` and `sha256_digest_encode`. The 32-byte intermediate stays inside the call. The only additional item-local Rust lint override is the synchronous caller in `src/native/mod.rs`. Its declaration joins the existing private extern block.

Rust supplies a readable immutable span and a distinct, exclusive 72-byte stack buffer. Both are byte-aligned and live for the call. C checks the exact input length and absence of NUL, then copies the bytes to a local terminated string. It checks the output pointer and exact capacity before attempting the codec, which uses a local 32-byte result. C discards the intermediate on decode failure, retains neither pointer and does no heap allocation. Decode failure can leave the local intermediate partially written. External output is only written after successful decode. Status 0 allows Rust to consume output. Status 1 is malformed. All other statuses are backend failures. Rust checks the prefix, digits and terminal NUL before constructing a string with fallible reservation. Direct Rust callers share the call's native crash domain. Bash already uses a fresh worker and deadline.

Canonicalization uses no cryptography, filesystem, registry, provider, TPM or kernel dependencies. Input provenance remains with the caller. A reference and an artifact inspection result establish separate structural facts. Establishing their correspondence would require independently computing and checking the artifact's digest.

## Control surfaces

One-shot Bash takes one literal argv operand and emits schema 1 with `command` and `digest`. A session request takes the same operand inside an array. This composition reports a supplied reference alongside structural declarations of a separately supplied artifact.

```bash
reference="sha256:$(printf '%064d' 0 | tr 0 A)"
canonical=$(shell/asl.sh digest normalize "$reference") || exit
structure=$(shell/asl.sh artifact inspect < docs/pass-03/qualification/structural-java.upatch) || exit
jq -n --argjson reference "$canonical" --argjson artifact "$structure" \
  '{reference: $reference.digest, artifact: $artifact}'
```

```json
{"schema":1,"command":"digest normalize","digest":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}
```

```json
{"schema":1,"id":"d1","op":"invoke","tool":"digest normalize","args":["sha256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"]}
{"schema":1,"id":"d1","ok":true,"result":{"schema":1,"command":"digest normalize","digest":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}}
```

Wrong arity returns 64. Data rejection returns 65 and maps to session `invalid_data`. Session argument shape and embedded NUL are rejected before argv construction as `invalid_arguments`. Default builds report unavailable (69). Native reply contract violations return 70. A failed output reservation returns 75 and maps to session `resource_exhausted`. One-shot failure emits no record. Session errors preserve the accepted request ID. Existing frame, argv, output and deadline limits apply.
