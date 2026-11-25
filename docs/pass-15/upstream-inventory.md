# Native primitive inventory

Source is pristine Shirudo `3dced1795c8772836f65e3efbcabd1f52f3de022`. Paths are relative to that checkout. Declarations in `util/*.h` are upstream source interfaces at this revision. The CLI dispatch in `shirudo.c` and `builtin-*.c` does not establish a stable C ABI.

| Candidate and source | Classification, contract and disposition |
| --- | --- |
| `guard_name_matches`, `util/identity.{c,h}` | Pure predicate over caller-supplied bytes. Bounded `strnlen` and `memcmp` only. Reads a 16-byte kernel-name field and up to 15 bytes of the expected name. No allocation, mutable state, I/O or privilege. `guard_map_check` in the same file and program checks in `util/image_guards.c` use it alongside other shape checks. `testing/unit/identity.c` covers truncation, exact short names and missing terminator. Select. |
| `serial_chunk_validate`, `util/serializer.{c,h}`, layout in `bpf/lib/serializer.h` | Pure fixed-field check over a borrowed chunk plus six expected scalars. Returns zero, `-EINVAL` for missing chunk or zero expected invocation ID, and `-EBADMSG` for disagreeing fields or payload length. Reads metadata only. No allocation or I/O in the selected leaf. `util/upatch_maps.c` uses it while assembling pages. The same translation unit contains lock and random ID operations. The helper `testing/helper/test-upatch-serializer-pages.c` and proof `testing/proofs/cbmc/serializer-chunk.c` provide evidence. Defer until a bounded consumer has a chunk and independent expectations. |
| `kernel_release_prefix_matches`, `util/kernel_release.{c,h}`; `tree_selectors_disjoint`, `util/bpm_tree_overlap.{c,h}` | Pure matching and conservative reasoning on borrowed strings and selector views. Already exposed by ASL. Upstream unit suites cover their semantics. |
| `sha256_digest_decode`, `sha256_digest_encode`, `util/hex.{c,h}` | Pure digest text codec on bounded ASL buffers, already composed by PASS 14. General hex helpers add formatting and variable output. `hex_alloc` transfers ownership of a heap result. |
| `conditions`, `status_verdict`, `status_reason`, `util/conditions.{c,h}` | Pure report formation from supplied structs and caller-owned storage. Private predicates assume related fields represent observations from `builtin-status.c`. `testing/unit/conditions.c` and t6004 cover synthetic inputs. Defer to avoid conveying authority when inputs are merely assertions. |
| `guard_map_check`, `identity_read_at`, `enforcement_active`, `util/identity.{c,h}` | Environmental observation via BPF map info/lookups, paths and prctl. File and descriptor lifetime and permission depend on the environment. Identity record contents are meaningful only within their provenance. Outside this pass. |
| `tree_selector_matches`, `util/bpm_tree_state.c`; `elf_build_id_fd`, `util/elf_target.{c,h}` | Environmental observation or mixed. Read configuration or descriptors and may allocate or initialize library state. Their call sites use host or artifact context. Outside this pass. |
| `verify_detached`, `cert_verify_chain`, `util/crypto{.h,_openssl.c}` | Mixed for this boundary. OpenSSL state, trust inputs, resources and time or provider policy need separate qualification. |
| `serializer_lock_acquire_at`, `util/serializer.{c,h}`; state changes in `builtin-init.c`, `builtin-upatch.c` and `util/loader.c` | Mutation. Filesystem locks and kernel enforcement depend on operator authority and state. Excluded. |

## Ranking and selection

1. Guard name comparison has direct diagnostic utility alongside artifact and selector operations, a small fixed work bound, an upstream unit suite and a simple independent direct oracle. The Makefile links `util/identity.o` into broader identity consumers. Compiling with function/data sections allows the Rust worker to retain only the predicate. Its libbpf includes are compile-time inputs.
2. Chunk validation has good semantic value but a more involved multi-field input contract. A caller would need independently maintained pagination and invocation context. Exposing it now would add transport complexity without an existing consumer.
3. Report aggregation has weaker composability because typed environmental evidence and preconditions are absent. Generic formatting would duplicate the current vocabulary's role.

A positive result establishes equality under Shirudo's fixed-width name rule, which admits collisions after truncation. BPF identity, provenance, object shape and enforcement require separate evidence. Empty/empty is accepted by the upstream predicate and is preserved for literal inputs.
