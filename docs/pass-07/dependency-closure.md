# Dependency closure

The feature adds ASL `native/selector.c` and unmodified `util/bpm_tree_overlap.c`. The adapter uses `native/selector.h`, `util/bpm_tree.h` (which includes `chain.h` and upstream misc/types helpers), and `util/bpm_tree_overlap.h`. The comparison unit also includes `util/kernel_release.h`. The already-linked `util/kernel_release.c` uses the inline prefix helper from `include/shirudo/string.h`.

`nm -u` observed the adapter depending on `calloc`, `free`, `memset`, `strcmp`, stack checking and `tree_selectors_disjoint`. The upstream overlap object referenced only `strcmp` and `kernel_release_prefix_matches`. The release selector probe retained the two comparison entry points and dropped the related `tree_add_*` functions. ELF runtime dependencies remain libc, libgcc and the platform loader. Publication parsing, JSON, cryptography, discovery, startup hardening and network services do not enter this link closure.

The comparator is pure over the supplied native objects. The adapter adds bounded temporary C heap allocation for nonempty maps and releases it within the call. No native initialization or mutable global state exists on this path. The default build still has no native prerequisites and the opted-in build verifies the clean upstream pin. Cargo dependency inventory contains ASL alone.
