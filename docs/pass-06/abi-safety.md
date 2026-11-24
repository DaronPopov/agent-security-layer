# Predicate ABI and safety

PASS 06 adds one declaration to the existing private extern block and one item-local unsafe override in `src/native.rs`. The override inventory now requires four sites in that module. Cargo denies unsafe elsewhere and ordinary modules forbid it. Existing ABIs are unchanged.

`asl_shirudo_kernel_prefix_v1` takes two pointer/length pairs. A present argument points to an immutable C string and its length includes the terminator. The adapter admits 1–256 bytes including the terminator, checks that it is the only NUL, and borrows both operands through a synchronous upstream call. A null release with length zero represents an explicitly absent fact. The prefix is always required. Pointer validity remains the private caller's responsibility. No output pointers, native handles, allocations, alias restrictions, callbacks or unwinding cross the ABI. Shared immutable input and overlapping read-only operand storage are allowed.

Rust obtains the pointers and lengths from `CStr` borrows. These are byte-aligned and valid for the call. Null is used solely for absence. The C implementation uses stack state and retains no pointers. Native matching uses libc byte/string operations and upstream has no initialization, mutable shared state or cleanup requirement on this path. Borrowed immutable operands and call-local state support concurrent independent calls. ASL exhaustively translates known statuses and fails on unknown replies.

The earlier [artifact ABI safety decision](../pass-05/native-container.md) and [attachment ABI contract](../pass-04/abi-contract.md) continue to govern their respective entry points.
