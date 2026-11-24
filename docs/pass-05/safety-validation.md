# Safety validation

The pinned toolchain is Rust/Cargo 1.100.0, rustfmt 1.11.0-stable, Clippy 0.1.100 and edition 2024. The local native toolchain was GCC 15.2.0, GNU binutils 2.46, and Clang 21.1.8 for diagnostics, on x86-64 GNU/Linux.

| Gate | Result |
|---|---|
| Cargo | Default and native-enabled fmt, all-target check, Clippy with warnings denied, all-target tests, doc tests, release builds and dependency inventory passed. LOC and unsafe override inventory passed. |
| Regression | Default 13 tests. Native-enabled 28 tests, including two unit tests. Both passed one compile-fail doctest. |
| Native oracle | The 21 instrumented upstream parser tests passed. The C harness compared BPF and Java results directly to upstream `upatch_open_memory` and accessors. The Rust pipeline compared the composed result to direct attachment inspection. |
| Fixtures | The Java fixture derives from upstream's unit case and contains dummy signature/JAR bytes. Locally constructed BPF load/unload fixtures encode structural input with dummy signature and loader bytes. The load fixture includes one XDP entry and the unload fixture a dummy payload reference. They are not deployable fixtures. |
| Malformed input | All prefixes and a one-bit mutation at each offset of the BPF load fixture, bad magic/version, out-of-range fields, absent and duplicate entries, unaligned decoder candidate, count disagreement, and artifact/count limits. A header-overlap case documents native acceptance. Rust unit tests deliberately supply overflowing, mismatched and out-of-bounds ABI replies. |
| Diagnostics | C differential/composition harness passed ASan, UBSan and leak detection. GNU linker wrapping forced the first attachment calloc to fail after successful container inspection. The result was resource exhaustion with untouched output. |
| CLI | Pinned version and artifact info commands returned exit 1 before dispatch with `mlockall` failure at 8 MiB hard and soft limits. No CLI differential asserted. |
| Preservation | Original upstream checkout stayed clean including ignored-file status. Rust lockfile and previous reports are unchanged. |

Reproduction from repository root with pinned upstream checkout:

```bash
probe=$(mktemp -d)
upstream="$PWD/foreign-repos/shirudo"
flags=(-std=gnu11 -O1 -g -D_GNU_SOURCE -D_FILE_OFFSET_BITS=64
       -funsigned-char -fno-strict-aliasing -fno-strict-overflow
       -fno-omit-frame-pointer -fsanitize=address,undefined
       -fno-sanitize-recover=all "-I$upstream" "-I$upstream/include")
sources=("$upstream"/util/{upatch,hex,string,malloc}.c)
clang "${flags[@]}" -I. tests/artifact_abi.c native/{artifact,attachment}.c \
    "${sources[@]}" -Wl,--wrap=calloc -o "$probe/artifact"
ASAN_OPTIONS=detect_leaks=1 "$probe/artifact" \
    docs/pass-05/qualification/bpf-load.upatch \
    docs/pass-03/qualification/structural-java.upatch
clang "${flags[@]}" -I"$upstream/util" "$upstream"/testing/unit/{unit,upatch}.c \
    "${sources[@]}" -o "$probe/upatch"
ASAN_OPTIONS=detect_leaks=1 "$probe/upatch"
```

The Rust unsafe inventory contains three item-local overrides in the private native module, one extern block and two call sites. The new call has no ownership transfer, callbacks, unwinding or inter-call retention. Native diagnostics cover the selected fixtures and mutation patterns. Exhaustive malformed coverage and race instrumentation remain outside the evidence.
