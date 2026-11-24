# Composition and architecture

```text
ArtifactSnapshot (owned bytes)
   -> inspect_artifact (immutable borrow)
      -> private native container ABI -> upatch_open_memory and view accessors
      -> checked Rust slice of the same snapshot
      -> existing attachment primitive -> prog_specs_parse / aggregate / free
   -> owned ArtifactObservation
```

A stateless C container invocation discovers exactly the section required for composition. It releases the native view and returns an offset and length along with scalar declarations. Rust checks output discriminants and counts, applies checked addition and range slicing, and supplies the extracted slice and enclosing counts to the existing attachment primitive. There is no public API for constructing an observation by applying a returned range to a different buffer. An unexpected range or failed attachment parse yields an error. Java loads and unload directives return an absent attachment observation.

The separate calls reuse both the PASS 04 ABI and safe Rust attachment interface. Putting both stages into one C invocation would duplicate the abstraction or move orchestration out of safe Rust. A scoped native handle would keep an input borrow and a native view alive without a demonstrated reuse case. The chosen view lifetime ends inside C, allowing ownership to stay flat. [Native container](native-container.md)

Limits are 16 MiB total, at most eight directory entries under upstream parsing, and individual regions contained within the input. ASL applies the existing 64-map, 256-program and 1 MiB attachment policies. Those caps constrain work and input-driven allocation. They do not bound process memory or latency independently of the allocator, input shape and caller. Container inspection allocates no native heap. Attachment parsing allocates and frees an array and any variable data described by it.

Existing subprocess contracts remain independent. The offline quote tool still has its PASS 03 qualification. CLI inspection, adversarial containment, verification and target operations retain separate boundaries. [PASS 04 hybrid architecture](../pass-04/architecture.md)
