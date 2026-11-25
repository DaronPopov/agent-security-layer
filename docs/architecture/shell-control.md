# Shell control contract

`shell/asl.sh help` prints usage on stdout. `shell/asl.sh qualify-memlock` takes the six PASS 09 positional arguments, uses the repository's fixed runner path and replaces itself with that runner. It preserves argv and the runner's exit status. Unsupported commands and argument counts return 64 on stderr. A missing delegate returns 69 on stderr. Zero arguments show help.

The shell exposes no production Rust operations because the package has no suitable production command-line interface. The Cargo qualification example is an operator-side test driver. The narrow permanent entry point runs no command from configuration text. Strict mode belongs to executable entry points. Sourced files declare functions only and leave the caller's shell options, traps and working directory alone. The shared functions print an explicit diagnostic or verify that a supplied path is absolute and executable. The qualification caller owns executable provenance, hashes, limits, headroom, diagnostics and reporting.

## Lifecycle

- Initialization consists of argument validation in a fresh invocation. Qualification then owns its private working directory and active process group. The caller owns the results directory and binary inputs.
- Shutdown in qualification signals its one owned group when active, waits for its wrapper and removes its owned private directory. Completed evidence remains in the results directory. Repeated cleanup of its internal directory has the same filesystem effect.
- The permanent control entry point owns no persistent session or transient directory. It exposes no initialize, shutdown or reset commands. There is no owned state to reset. A new invocation establishes a fresh context.

No MCP transport or JSON-RPC lifecycle is implemented. [Runner contract](../pass-09/runner-design.md) · [Authority law](authority.md)
