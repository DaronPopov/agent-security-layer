# Protected workload harness

The harness uses five independently owned transient user scopes with unchanged 96 MiB memory, zero swap, one CPU and 16 PIDs per workload. The workers run together across the full experiment and are never children of ASL. Each scope and process has an exact identity. The parent closes the owned input pipes for normal teardown.

Each workload has a separate correctness oracle. CPU sums integer squares against a closed form. Numerical reduction checks an exactly representable scaled sum. Resident computation touches every page in a 24 MiB buffer and verifies a checksum. The stateful request handler checks each independent counter transition against request sequence. Allocation repeatedly allocates and drops four 512 KiB blocks and checks sampled bytes. These workloads are synthetic. The stateful handler measures in-process request service time.

The harness records raw phase counters, timing summaries and identity evidence. Process-local faults and context switches come from getrusage. Cgroup CPU, pressure and memory counters come from each protected scope. Throughput uses work completed per measured worker interval. Cache and bandwidth counters are outside the harness. Page touching and byte allocation represent memory traffic, without attributing shared-hardware interference to a specific component.

The comparison rules, fixed before the experiment, are recorded in [interference analysis](interference-analysis.md).
