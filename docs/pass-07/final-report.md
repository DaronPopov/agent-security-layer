# PASS 07 final report

ASL now compares bounded deployment selectors using pinned Shirudo computation. It establishes declared exclusions and reports when an exclusion was not demonstrated. Deployment success, authority and real target satisfiability remain separate.

| Item | Result |
|---|---|
| Revisions | ASL started at published `4d4338d13807bbc931ff231fab144b7e529587a5`. Final revision is the commit containing this report. Shirudo remains clean at `3dced1795c8772836f65e3efbcabd1f52f3de022`. |
| Native inventory | Offline overlap, publication representation, withdrawal helpers and live discovery are distinct. Only offline disjointness and its pure helpers enter the link closure. [Machinery](selector-machinery.md) |
| Qualified categories | Architecture, kernel build ID, kernel release prefix, kernel config and label maps. [Semantics](selector-semantics.md) |
| Mathematical scope | Symmetry, self-comparison, wildcard, duplicate alternatives and ordering are accounted for. Native false cannot establish a real satisfying target. |
| Public API | `SelectorConstraints`, `Requirement`, immutable `Selector::new`, `compare`, `SelectorRelationship` and `SelectorError`. [Domain and bounds](selector-domain.md) |
| Model and ABI | Model A, with a new hidden `asl_shirudo_compare_selectors_v1` and temporary C materialization. Scalar result and unconditional allocation cleanup. [Architecture](architecture.md) · [ABI](abi-safety.md) |
| Bounds and ownership | Five fixed groups, at most 16 alternatives/list, 64 keys/map, 255 bytes/text and 569,477 encoded bytes per selector. Up to four allocations totaling 1,115,136 table bytes for a pair. Key and alternative comparisons are pairwise. |
| Closure and unsafe | Two added translation units. No new runtime libraries or Rust dependencies. One extern block, four private unsafe call sites, five documented overrides total. [Closure](dependency-closure.md) |
| Validation | All default and native Cargo gates passed. 39 native-enabled tests plus one doctest, six upstream suite cases and 1,664 matrix adapter comparisons plus one maximum-size oracle check. Sanitizers and four allocation failure positions passed. Maximum independent concurrent comparisons passed; TSan was not run. [Validation](native-validation.md) |
| Performance | Warm 116 ns to 904 µs across the measured workloads, 4,508 KiB peak RSS. Archive 60,418 bytes, native rlib 188,442 bytes, benchmark ELF 4,558,384 bytes. [Performance](performance.md) |
| Source LOC | 2,415 lines across 28 source and automation files. Largest 188 lines in `tests/native_selector.rs`. Zero violations. |
| Composition and blockers | Selectors remain separate from artifact contents, observations and trust. Pinned CLI still fails memory locking before dispatch. No host discovery was embedded. [Composition](composition.md) |

## Recommended PASS 08

Qualify a concrete caller that combines artifact structure with independently sourced deployment facts. Evaluate whether caller-supplied facts justify a bounded selector-matching operation without importing the live target runtime. Preserve explicit missing facts and authority boundaries. Measure large real declarations before considering persistent native state.
