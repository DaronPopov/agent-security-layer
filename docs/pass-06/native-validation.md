# Native validation

Tested on x86-64 GNU/Linux with Rust/Cargo 1.100.0, edition 2024, rustfmt 1.11.0-stable and Clippy 0.1.100. GCC 15.2.0 compiled the archive. GNU binutils 2.46 supplied ar/nm/readelf. Clang 21.1.8 provided ASan and UBSan with integrated leak detection.

| Gate | Result |
|---|---|
| Cargo default | Format, check, Clippy with warnings denied, all-target tests, doctest, release build, dependency and LOC inventory passed. 13 tests and one compile-fail doctest. |
| Cargo with native feature | Same gates passed. 33 tests (three units, 30 integration) and one compile-fail doctest. |
| Upstream | Instrumented `kernel_release` 3/3, `conditions` 10/10 and `kconfig` 5/5. The separate upstream `t6004-conditions.sh` passed 22/22 using its synthetic status driver. The latter two units and t6004 inform family discovery, and only the release suite is an oracle for the selected predicate. |
| Native differential | 144 present operand pairs agreed with the upstream leaf in the instrumented C ABI harness. Boundaries, absent facts, invalid null-pointer/length combinations, early NULs, truncated spans and 255 positional NUL mutations were checked separately. |
| Native diagnostics | ASan, UBSan and leak detection passed the harness and reduced unit builds. There is no allocator path to inject. TSan and CBMC were not run. |
| Rust semantics | Covers delimiters, case, non-UTF-8, nonnumeric interpretation, absent vs empty, byte limits and unexpected ABI statuses. Four bounded scoped threads alternate oversized inputs and deterministic native matches/nonmatches. |
| CLI | Pinned `shirudo version --version-id` again exited 1 at startup memory locking. No CLI entry point provides an independent pure leaf operation. No CLI parity was claimed. |
| Preservation | Pinned upstream HEAD and porcelain status including ignored files verified. No upstream source changes. Cargo.lock and prior pass reports unchanged. |

Run the sanitizer build from the ASL root:

```bash
probe=$(mktemp -d)
u="$PWD/foreign-repos/shirudo"
flags=(-std=gnu11 -O1 -g -D_GNU_SOURCE -funsigned-char
       -fno-omit-frame-pointer -fsanitize=address,undefined
       -fno-sanitize-recover=all "-I$u" "-I$u/include" "-I$u/util")
clang "${flags[@]}" -I. tests/condition_abi.c native/condition.c \
    "$u/util/kernel_release.c" -o "$probe/condition"
ASAN_OPTIONS=detect_leaks=1 "$probe/condition"
for suite in kernel_release conditions kconfig; do
    clang "${flags[@]}" "$u"/testing/unit/{unit,"$suite"}.c \
        "$u"/util/{kernel_release,conditions,kconfig,string,malloc}.c -o "$probe/$suite"
    ASAN_OPTIONS=detect_leaks=1 "$probe/$suite"
done
```

For t6004, export a disposable archive of pinned HEAD. In that directory compile `testing/helper/test-conditions.c` with `util/{conditions,string,malloc}.c` using GNU C11, `-O2 -Iinclude -I.`, and output to `testing/helper/test-conditions`. Run `sh testing/functional/tamperproof/t6004-conditions.sh`. This is unprivileged fixture evaluation and needs no kernel changes.
