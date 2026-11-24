# Selective hybrid architecture

PASS 01 and PASS 03 kept Shirudo's executable paths behind subprocesses based on real process-wide hardening and private layouts. PASS 04 adds one feature-gated path for leaf computation after exposing a concrete linkage, ownership and initialization boundary. Existing execution contracts and the qualified quote-check subprocess remain valid.

```text
Consumer
  ├── shirudo::inspect_attachment_metadata (safe, opt-in)
  │     └── private native -> ASL C ABI -> pinned Shirudo parser
  └── execution contracts -> subprocess boundary
        ├── offline quote tool, qualified in PASS 03
        └── independent operator and target contexts
```

The public Shirudo module maps a checked native outcome into an owned summary. It depends on `domain` and private `native`. The private module depends only on `domain` for the error vocabulary. The execution contract remains independent. `build.rs` owns native selection and linkage. `native/attachment.{c,h}` owns ABI and C cleanup. This fits one Cargo package and a flat private Rust module.

The default feature set builds without a Shirudo checkout. The native feature tracks an exact Git revision and has an explicit target, compiler and development-header requirement. Native code shares the client's address space, allocator and failure domain. Keep adversarial processing isolated when required. This slice has no verifier, signer, target deployment or filesystem discovery facility. Full artifact inspection via the CLI retains its PASS 03 qualification status.
