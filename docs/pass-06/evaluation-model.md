# Evaluation model and architecture

```text
Immutable artifact bytes -> container/attachment inspection -> structural observation
Borrowed prefix + caller-supplied release -> native predicate -> match outcome
Evidence + independent trust policy -> verification (not exposed here)
```

The opt-in `condition::evaluate_kernel_release_prefix` takes `&CStr` and `Option<&CStr>`. The prefix is required. The release represents supplied fact bytes or explicit absence. Independently observed data or verified data can be carried by callers separately. The function itself attaches no provenance or authority. `ReleasePrefixOutcome` contains `Matched`, `NotMatched` and `MissingRelease`. `ReleasePrefixError` distinguishes an operand limit and unexpected ABI response.

Model A is stateless evaluation, with no condition parsing stage beyond validating the operand representation. No native condition tree exists here. A prepared representation would retain or copy bytes and adds no established semantic utility. The Rust API borrows existing C strings and makes no copies or allocations. Constructing an owned `CString` is a choice at the caller boundary.

The limit is 255 payload bytes per operand plus terminator, based on upstream tree text capacity of 256 including NUL. The leaf itself accepts any valid C string. ASL enforces its standalone bound independently for both operands, even when the release is absent. There are two operands, no recursion, and a bounded number of linear scans over admitted bytes. This describes the computation, not a process time or memory guarantee. (`util/bpm_tree.h:20,49–54`.)

The condition module depends only on the private native bridge. Artifact and subprocess contracts are unchanged. A tree operation can associate a selector and an artifact descriptor, but the predicate does not read artifact bytes. Full selector discovery, trust validation and deployment remain independent operations. [Condition machinery](condition-machinery.md) · [Artifact composition](../pass-05/composition.md)
