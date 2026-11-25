# Process isolation

The library launches a standalone helper with the standard library's normal process spawn path. It installs no post-fork Rust callback. Once the helper executable is running in its own process, it reads, applies and verifies its limits and execs the trusted command. The target and helper share a PID across exec; the parent never sets its own limits or calls cross-process mutation. The target inherits the hard limit without privileged setup.

Three Unix socket pairs carry stdout, stderr and the helper handshake. The helper clones the handshake descriptor with close-on-exec and replaces target stdin with null. Target output cannot be confused with the helper record. Parent reads are nonblocking and fairly service each stream in bounded chunks. The control channel is capped at 256 bytes, each target stream at the caller's requested bound, and capture ends on EOF and direct-child exit. Deadline and overflow trigger kill and wait for the direct child. Unexpected lingering writers cause a capture error instead of an indefinite read.

This is direct-process supervision for trusted non-forking commands. Process-tree containment is outside this contract. As with normal OS process supervision, spawn or final reap can be delayed by the OS, including a process held in uninterruptible kernel sleep. Caller-supplied environment and filesystem paths are trusted inputs. The helper is an ordinary unprivileged executable.

The runner tests lowered soft limits only in disposable processes. Four concurrent helper executions verified an independent soft-limit increase through a real exec, read the preserved hard limit after exec and left the test supervisor's limits unchanged. Sleeping and flooding direct commands exercised kill and reap paths.
