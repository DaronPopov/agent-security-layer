# Native validation

Rust 1.100.0, edition 2024, Cargo 1.100.0, rustfmt 1.11.0-stable and Clippy 0.1.100 ran on Linux x86-64. Formatting, locked checks, Clippy with warnings denied, all-target tests, doctests, optimized builds, dependency inventory and the handwritten source limit gate passed. There were **17 default tests**, **49 native tests** and **one compile-fail doctest in each lane**. The largest handwritten file was 188 lines. Both dependency inventories listed ASL alone.

| Evidence | Result |
|---|---|
| Pure Rust | Zero observed limits, reserved finite sentinel, maximum finite allowance, unlimited, inconsistent and missing observations, exact boundaries, frozen policy, unauthorized adjustment and concurrent evaluations. |
| Real kernel | Observation, already-satisfied limit, above-ceiling rejection before spawn, concurrent 0-to-1-byte soft adjustment in a disposable process, hard limit observed after exec and parent preservation. |
| Real process lifecycle | Nonzero exit preserved, exec error translated independently, sleeping child terminated on deadline and flooding child terminated on overflow. Strace observed SIGKILL and a successful wait4 reap in both cases. |
| Synthetic ABI and protocol faults | Initial getrlimit error, setrlimit EPERM, failed verification read, post-set mismatch, changed inheritance, unlimited round trip and malformed or mismatched helper evidence. |
| Real production startup | Native memory-lock failure after successful admission and verification at 8 MiB. Linux rejected attempted higher and unlimited hard ceilings. |

The child adjustment harness entry is also counted by Cargo. Its actual OS assertions run in a nested invocation launched with a lowered soft limit.

The resource ABI harness and unchanged harnesses for attachment, artifact, condition and selector passed with ASan, UBSan and leak detection. Pinned upstream suites passed for upatch (21), kernel release (3), conditions (10), kconfig (5) and selector overlap (6). The pinned t6004 conditions fixture suite also passed 22 cases. The selector differential cases and wrapped allocation failures were exercised by the existing harness.

Run the resource fault injection from the repository root.

```sh
out=$(mktemp -d)
clang-21 -Wall -Wextra -Werror -O1 -g -fsanitize=address,undefined \
  -fno-sanitize-recover=all tests/resource_abi.c native/resource.c \
  -Wl,--wrap=getrlimit,--wrap=setrlimit -o "$out/resource-abi"
ASAN_OPTIONS=detect_leaks=1 "$out/resource-abi"
```

[Cargo validation](../pass-02/validation.md) · [Production CLI qualification](cli-qualification.md)
