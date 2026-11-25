# Composition

1. Own the artifact bytes in `ArtifactSnapshot` and inspect them for structural observations, such as declared XDP classes.
2. Independently construct selectors for deployment requirements. A publication can associate those requirements with an artifact descriptor. The artifact container itself carries no tree selector.
3. Compare selectors offline. A proven exclusion can rule out a declared common-target conflict. A non-disjoint result leaves that question open and can be combined with artifact observations for review.
4. When a caller has a concrete release fact, the PASS 06 prefix predicate separately evaluates that fact. No full selector-to-host evaluation is implied.
5. Keep signature checks, fact provenance, authorization and deployment with their independent boundaries.

This composition uses ordinary owned and borrowed values. There is no shared generic result type, workflow engine or privilege transfer. Execution contracts and capability reporting remain independent. The native artifact inspector is qualified for the pinned scope, while the production CLI capability is still unqualified.
