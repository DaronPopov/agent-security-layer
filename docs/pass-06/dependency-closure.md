# Dependency closure

The opt-in build adds ASL `native/condition.c` and pinned Shirudo `util/kernel_release.c`. The adapter includes `native/condition.h`, `util/kernel_release.h` and libc headers. The upstream object additionally uses `include/shirudo/string.h` and its transitive upstream headers. It inline-expands the prefix helper.

`nm -u` observed `condition.o` needing `kernel_release_prefix_matches` and `memchr`. `kernel_release.o` needs `strlen` and `strncmp`. A release-linked Rust benchmark retained the hidden `asl_shirudo_kernel_prefix_v1` and the upstream leaf. The linked runtime inventory remains `libgcc_s.so.1`, `libc.so.6` and the ELF loader, with no crypto, gzip, JSON, TPM or other new dependency on this path. Allocation failure injection is unnecessary for this nonallocating operation. No allocation symbol is referenced by the two new objects.

The native archive has eight members in explicit order: attachment, artifact, condition, kernel_release, upatch, hex, string and malloc. The first three are ASL adapters. Archive-wide references still include the existing artifact parser closure. The command compiler, GNU C11 flags, hidden visibility, archiver and Git pin/clean check are unchanged. The default Cargo build runs without a native checkout or compiler. Rust dependency inventory contains ASL alone.
