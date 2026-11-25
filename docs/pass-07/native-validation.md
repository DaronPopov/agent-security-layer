# Native validation

Tested on x86-64 GNU/Linux with Rust 1.100.0 (0ef1bc386), Cargo 1.100.0 (3acc79c0c), rustfmt 1.11.0-stable, Clippy 0.1.100, edition 2024, GCC 15.2.0 (Ubuntu 15.2.0-16ubuntu1), GNU binutils 2.46 and Clang 21.1.8 (6ubuntu1).

- Default and native: formatting, locked checks, Clippy with warnings denied, all-target tests, doctests, optimized builds, dependency inventory and LOC gate passed. Default 13 tests, native 39 tests, one compile-fail doctest in each.
- Upstream `testing/unit/bpm_tree_overlap.c` passed 6/6 against the unchanged pinned operator archive in the isolated PASS 03 build.
- The C harness generated 832 comparisons of directly constructed upstream objects, checked each operand order at the adapter (1,664 calls), checked a maximum-size selector against the native oracle, and checked recovery after errors. It covered exact values, release boundaries, category combinations, map conflicts and wildcard/self cases.
- ASan, UBSan and integrated leak detection passed. Unreadable null, admitted truncated spans, over-limit spans/counts, embedded NUL, duplicate keys and trailing input were tested. GNU linker allocation wrapping failed each of the four allocation positions in turn, including partial second-operand construction. No leak was reported. Arbitrary non-null invalid addresses are outside the ABI contract.
- Rust tests cover duplicate/conflicting keys, empty collections, text and alternative bounds, equivalence under reordering and duplicates, symmetry, wildcard and expected conflicts. Maximum selectors are independently owned after their source facts drop. Scoped threads compared both operand orders with immutable inputs. Source review found no shared state beyond ordinary libc allocation. TSan was not run.
- Unknown native replies remain errors. The compiler and source inventory verified unsafe confinement. The pinned CLI still exits at the memory-lock gate.

Reproduce the instrumented standalone harness from the repository root:

```sh
out=$(mktemp -d)
u="$PWD/foreign-repos/shirudo"
clang -std=gnu11 -O1 -g -fsanitize=address,undefined -fno-sanitize-recover=all \
    -I. -I"$u" -I"$u/include" tests/selector_abi.c native/selector.c \
    "$u/util/bpm_tree_overlap.c" "$u/util/kernel_release.c" -Wl,--wrap=calloc -o "$out/abi"
ASAN_OPTIONS=detect_leaks=1 "$out/abi"
```
