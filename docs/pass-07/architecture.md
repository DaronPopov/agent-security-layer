# Selector architecture decision

Model A is the qualified design. The `selector` module owns the public domain and validation. The private native Rust module borrows both selectors' encoded spans. C materializes temporary pinned upstream structs, invokes an unchanged pure comparison, and frees all map allocations before returning. The public result is an observation about declarations.

A persistent native handle could amortize larger temporary materializations but would impose allocator pairing, object lifetime and concurrency contracts on Rust. No representative production workload establishes that need. Restricted extraction is unnecessary because the overlap object links without the live selector evaluator or publication machinery.

Artifact structure, a standalone fact predicate, selector comparisons and execution remain separate public responsibilities. Dependencies run from the selector module toward the private ABI. No dependencies point back to the public selector module from the native bridge. The release predicate remains separately useful and shares the upstream leaf only at native linkage. [Composition](composition.md)
