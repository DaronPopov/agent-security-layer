# Native validation

Host and target were x86-64 GNU/Linux on Ubuntu 26.04.1, with 8 MiB soft and hard memory-lock limits. GCC `15.2.0` (Ubuntu `15.2.0-16ubuntu1`) compiled the archive. GNU binutils `2.46` supplied ar, nm, readelf and GNU ld.bfd. Clang `21.1.8 (6ubuntu1)` supplied the ASan, UBSan and LSan instrumentation. Rust `1.100.0 (0ef1bc386 2026-11-09)` bundled LLVM and rust-lld 23.1.5. Runtime glibc was 2.43 and strace was 6.19. Cargo `1.100.0 (3acc79c0c 2026-11-05)`, rustfmt `1.11.0-stable (0ef1bc3860 2026-11-09)` and Clippy `0.1.100 (0ef1bc3860 2026-11-09)` were selected by the existing pin.

| Gate | Evidence |
|---|---|
| Standard Cargo | fmt check, locked all-target check, all-feature Clippy with warnings denied, default and native all-target tests, both doctest modes, both optimized builds and dependency inventory passed. |
| Rust outcomes | Default 13 integration tests. Native mode 18 integration tests plus one private unit test. Both modes passed one compile-fail doctest. |
| Upstream oracle | All 21 upstream upatch tests passed through the upstream archive linkage and separately in an instrumented reduced build. |
| Native diagnostics | ASan/UBSan with leak detection passed the C ABI harness and upstream suite. The harness reads an unaligned input, rejects null ABI pointers, preserves output sentinel on failure and repeatedly tests truncated and nested partial-allocation rejection. |
| Concurrent calls | Four scoped Rust threads each performed 128 checks on private buffers, then mutated the source and checked the retained summary. Source review found no mutable shared upstream state on this path. TSan and deliberate allocator failure injection were outside the runs. |
| Unsafe confinement | Compiler deny by default, forbid in ordinary production modules, exact override inventory check in tests. A scratch probe attempting `allow(unsafe_code)` inside `shirudo.rs` failed with E0453. |
| Checkout guards | Baseline check succeeded with no upstream checkout. Native build rejected a missing checkout and scratch copies with wrong HEAD or a dirty file. Original upstream remained pinned and clean. |

Re-run the diagnostics from the ASL root with a scratch output directory and the pinned upstream checkout.

```bash
probe=$(mktemp -d)
upstream="$PWD/foreign-repos/shirudo"
flags=(-std=gnu11 -O1 -g -D_GNU_SOURCE -D_FILE_OFFSET_BITS=64
       -funsigned-char -fno-strict-aliasing -fno-strict-overflow
       -fno-omit-frame-pointer -fsanitize=address,undefined
       -fno-sanitize-recover=all "-I$upstream" "-I$upstream/include")
sources=("$upstream"/util/{upatch,hex,string,malloc}.c)
clang "${flags[@]}" -I. tests/native_abi.c native/attachment.c "${sources[@]}" -o "$probe/abi"
ASAN_OPTIONS=detect_leaks=1 "$probe/abi"
clang "${flags[@]}" -I"$upstream/util" "$upstream"/testing/unit/{unit,upatch}.c \
    "${sources[@]}" -o "$probe/upatch"
ASAN_OPTIONS=detect_leaks=1 "$probe/upatch"
```

## Footprint and initialization

An optimized Rust probe linked through the normal native-enabled rlib and repeatedly inspected one 176-byte XDP metadata block, black-boxing input and result. That path makes one array allocation and releases it. Nested target records can allocate further buffers. The first observed parse after main started was 566 ns. Five batches of 500,000 calls measured 21.08–22.62 ms per batch, or approximately 42–45 ns per call on this fixture. GNU time reported 2,220 KiB peak process RSS. These are single-host warm-loop observations. No process startup cost is included in the call timings. No explicit native initialization is invoked.

The probe ELF measured 4,510,400 bytes, the native-enabled Rust rlib 102,860 bytes and the C archive 43,324 bytes. The Rust probe size includes its standard library/toolchain footprint and is not an incremental native cost. A targeted strace run observed no `mlock`, `mlockall`, `bpf` or `keyctl` calls. The operation does not enter or bypass a CLI startup path. No equivalent subprocess benchmark exists for this raw metadata operation. The main CLI remains blocked in this runner.
