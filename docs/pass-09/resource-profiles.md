# Resource profiles

The results directory is the run identity. Join the command class in `trials.tsv` to the appropriate executable in `inputs.sha256`. The two .ldd files and `loader.sha256` identify the resolved closure. Known and malformed classes use the fixture digests in `inputs.sha256`. `environment` records frozen policy, limits and host observations. In a shared evidence copy, local paths or account names can be redacted without altering the digest keys.

`trials.tsv` is ordered by coarse budget, command and repetition, then refinement by command and probe order. Each row references its bounded stdout, stderr, driver record and privilege check in a per-trial directory. A completed transcript supplies native status and verified soft/hard values. `PassedToDispatch` requires pinned command-specific output evidence. `MalformedRejected` is expected dispatch behavior. These labels establish neither trust nor a verdict. Timeouts or output cap failures retain their typed error record because PASS 08 does not return partial capture.

`unavailable.tsv` records unavailable coarse budgets and `brackets.tsv` records the latest all-failed and earliest observed all-dispatched endpoints. Zero means no endpoint. Separate diagnostic records contain syscall trace and sampled process status. The checked-in evidence includes the trial records and raw trial streams combined into JSON Lines, diagnostics, redacted identity metadata and timing records. [Evidence directory](evidence/)

For this build there is a failed endpoint at 8192 KiB for all four command classes and no successful observed budget. Workload growth after production startup remains unqualified. These records do not set an ASL default or confer authority.
