# Native resource ABI decision

PASS 08 extends the private native boundary with `src/native_resource.rs` and `native/resource.c`. It adds two item-local unsafe lint overrides in that Rust file, for the extern declaration and the synchronous call. The rest of the Rust package retains the existing unsafe policy. The source inventory checks both the original native module and the new boundary, including nested source paths.

The closure is libc `getrlimit` and `setrlimit` for `RLIMIT_MEMLOCK` only. The native adapter never takes a PID, and ASL never uses cross-process `prlimit`. On this glibc host the libc calls lower to the `prlimit64` syscall on self. Linux x86-64 GNU is the existing native feature target. C compile-time assertions verify 64-bit `rlim_t` storage and the all-ones infinity encoding. Rust validates the sentinel through its domain constructors and checks errno narrowing with `i32::try_from`.

`asl_memlock_v1` takes scalar mode and limit values, plus one output pointer to three aligned writable `u64` slots owned by the Rust stack. C writes soft, hard and errno slots, retaining no addresses. C owns all native rlimit structs on its stack. There are no allocations, callbacks or retained state. The adapter reports observation, set failure, verification failure or changed inheritance as distinct statuses. OS errno is captured immediately after the failing call.

In observation mode the library wrapper passes no configuration and performs a single read. The separately executed helper is the only caller of configuration mode. It requires an exact inherited pair, refuses to lower the soft limit or overshoot the hard one, submits the inherited hard value unchanged and checks the pair again afterward. The operational authority model assumes a trusted runner without another process concurrently rewriting the helper's limits. These libc interfaces offer no compare-and-set for a hostile external writer.

[Process isolation](process-isolation.md) · [Previous ABI decision](../pass-07/abi-safety.md)
