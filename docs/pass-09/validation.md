# Validation

Ran Bash syntax checks for every qualification script and ShellCheck 0.11.0 with sourced modules from both entry points. ShellCheck was extracted from an Ubuntu package in scratch space.

The Bash validation suite passed 19 checks. It covers malformed and overflowing policy values, unit conversions, unsupported backend, denied unlimited inheritance, missing executable, actual versus expected limit mismatch, missing target exec, timeout, overflow, privilege rejection, command evidence classification, deterministic order, unavailable budgets, private-directory cleanup on partial completion/interruption, foreground target termination and parent limit preservation. Synthetic ELF fixtures supplied controlled dispatch, sleep and flooding. They carry no production qualification.

```sh
cargo build --locked --release --features native-shirudo --bin asl-memlock-exec --example qualify_memlock
for file in scripts/qualification/*.sh; do bash -n "$file" || exit; done
shellcheck -x scripts/qualification/run.sh scripts/qualification/test.sh
scripts/qualification/test.sh
```

All existing default and native Cargo gates passed with Rust 1.100.0, edition 2024, 17 default tests and 49 native tests plus one compile-fail doctest in each lane. Dependency trees contain only ASL. The largest handwritten source file is 188 lines; the new example is 135. Five ASan/UBSan/leak ABI harnesses passed. Pinned upstream upatch (21), kernel release (3), conditions (10), kconfig (5), overlap (6) and t6004 (22) cases passed. The pinned checkout was pristine, including ignored status. [Cargo gates](../pass-02/validation.md) · [Prior sanitizer recipes](../pass-08/native-validation.md)
