# PASS 06 final report

ASL qualified one independent native predicate: Shirudo's kernel-release prefix match. The safe feature-gated API maps explicitly supplied bytes to match, non-match or missing release, with a separate error for exceeded limits or invalid native replies.

| Item | Result |
|---|---|
| Revisions | ASL started at `bb9aab96234c03096ff181218b84aef6ad5ce913`. The final revision is the commit containing this file. Upstream stayed pinned and clean at `3dced1795c8772836f65e3efbcabd1f52f3de022`. |
| Inventory and selection | Tree selector parsing/serialization, live target selection, overlap, kconfig line parsing, health aggregation and related version helpers were distinguished. Only `kernel_release_prefix_matches` enters the new native path. [Machinery](condition-machinery.md) |
| Semantics and API | `condition::evaluate_kernel_release_prefix`, `ReleasePrefixOutcome`, `ReleasePrefixError`. A required prefix and optional release borrow caller-owned C strings. Byte-exact comparison at end, dot or hyphen. No prepared condition owner. [Evaluation model](evaluation-model.md) |
| Resource and provenance | Two operands, each up to 255 bytes before NUL, with bounded linear scans and no allocation or external discovery. Missing release is ASL policy. Successful evaluation attaches no trust to the supplied facts. [Semantics](condition-semantics.md) |
| Native ABI and dependencies | Adds hidden `asl_shirudo_kernel_prefix_v1` beside the existing two entry points. Adds one adapter and one upstream translation unit. No additional native runtime libraries or Rust dependencies. [Dependency closure](dependency-closure.md) |
| Unsafe inventory | One private FFI module, one extern block, four item-local overrides total and three unsafe calls. No new pointers in the public API. [ABI safety](abi-safety.md) |
| Differential and diagnostics | 144 pairwise agreements. 18 upstream unit cases and 22 synthetic health fixtures passed. ASan, UBSan and leak detection passed. Malformed inputs, size boundaries, repeated failures and scoped concurrency covered. Allocator failure injection is inapplicable because the leaf and adapter allocate nothing. [Validation](native-validation.md) |
| Artifact and trust boundary | Upstream associates selectors with artifacts in tree publications, outside the artifact container. Artifact inspection and predicate evaluation remain independent. Full tree evaluation requires facts and discovery beyond this API. |
| Performance | Warm Rust probe approximately 8.79–18.98 ns per call across 3–255 byte operands. Peak process RSS 2,164 KiB. Archive 50,156 bytes, native rlib 145,540 bytes and linked probe 4,539,152 bytes. [Performance](performance.md) |
| LOC and gates | 1,786 handwritten lines across 23 files, largest 177 lines in `tests/native_attachment.rs`. Zero above 200. All required default and feature-enabled Cargo gates passed. Rust 1.100.0 and the zero-dependency lockfile remain pinned. |

The existing CLI memory-lock blocker persists. The result qualifies neither a reusable tree condition parser nor general expression evaluation. Tree selectors, live discovery and health verdict qualification remain separate decisions.

## Recommended PASS 07

Qualify a second explicit fact operation only if a real selector consumer needs it. A bounded kconfig record reader or closed fact comparison is a narrower experiment than importing the entire tree evaluator. Keep publication selectors independent of immutable artifact bytes, and retain the process boundary for target discovery and authority.
