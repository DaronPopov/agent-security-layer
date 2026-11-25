# Dependency closure

Both Cargo dependency trees contain ASL alone. The lockfile, package, edition and Rust toolchain remain unchanged. The default policy has no C dependency.

The optional native archive adds one C object for libc resource-limit calls. The helper uses the Rust standard library for command/exec, owned file descriptors, Unix sockets and I/O. The existing native feature build uses the same pinned Shirudo checkout, compiler, archiver and source verification as PASS 07. No additional upstream source enters the resource adapter.

The native integration suite uses Linux procfs and standard Ubuntu tools `prlimit`, `cat`, `false`, `yes` and `sleep`. The qualification probes additionally use strace, GNU time, the rebuild inputs listed under PASS 03, and the sanitizer compiler. The shipping resource path invokes only its installed helper and the caller's target. [Operator build closure](../pass-03/native-build.md)
