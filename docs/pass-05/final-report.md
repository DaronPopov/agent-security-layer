# PASS 05 final report

ASL now inspects an immutable `.upatch` snapshot and composes the pinned container reader with the existing attachment reader. The result is an owned structural observation. The service performs no verification or external effects.

| Item | Result |
|---|---|
| Revisions | ASL began at `1062863d792e746e55fcdb62d2708075a343396a`. The final revision is the commit containing this file. Shirudo remained clean at `3dced1795c8772836f65e3efbcabd1f52f3de022`. |
| Formats and functions | v1 BPF and Java upatches. Qualified memory open, attachment/JAR/unload section accessors and close under the adapter's scope. FD open remains outside the interface. [Artifact format](artifact-format.md) |
| Ownership and ABI | Owned immutable Rust vector, stateless stack container view, scalar ABI reply. New private `asl_shirudo_artifact_v1`; existing `asl_shirudo_attachment_v1` reused. [Native container](native-container.md) |
| API | `ArtifactSnapshot::new/as_bytes`, feature-gated `inspect_artifact`, owned `ArtifactObservation`, backend/directive enums and `ArtifactError`. Existing raw attachment API remains. [Artifact model](artifact-model.md) |
| Composition and limits | Same-snapshot checked attachment slicing. 16 MiB container, eight upstream directory entries, 1 MiB attachment, 64 maps and 256 programs. Outputs describe declared structure and XDP classes. Cryptographic identity, policy correctness, deployability and authorization remain unestablished. [Composition](composition.md) |
| Tests | Default 13 tests and one doctest. Native mode 28 tests and one doctest. All required Cargo gates passed. 21 upstream parser tests and the C differential/ABI harness passed diagnostics, including forced first allocation failure. CLI version/inspection remain blocked before dispatch by memory locking. [Safety validation](safety-validation.md) |
| Footprint | 46,396-byte C archive, 130,358-byte native Rust library. Warm composed inspection 76–90 ns for the measured fixture at three storage sizes. Peak RSS 2,292–6,260 KiB. [Performance](performance.md) |
| Dependencies and unsafe | One new adapter C translation unit. No new native runtime libraries or Rust dependencies. Three item-local unsafe overrides in the private FFI module. No public raw pointers. |
| LOC | 1,508 physical lines across 18 handwritten source or automation files. Largest is `tests/native_attachment.rs` at 177. Zero files above 200. |

The pipeline qualifies a narrow in-process structural computation on the pinned native ABI. Decoder layouts requiring unaligned typed views are outside the slice. Native processing of adversarial inputs still needs an independently contained process where faults matter. There is no whole-artifact digest association.

## Recommended PASS 06

Establish a contained structural inspection path for adversarial inputs and qualify parity with the pinned CLI on a runner with sufficient memory-lock allowance. Extend the fixture matrix with representative compiler-produced artifacts and varied attachment layouts. Consider content identity or verification only as separately evidenced operations.
